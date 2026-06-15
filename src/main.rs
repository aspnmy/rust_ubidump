use clap::Parser;
use anyhow::Result;
use std::fs::File;
use std::io::{Read, Seek, stdout};
use std::path::Path;

mod error;
mod utils;
mod ubifs;

use crate::error::UbiDumpError;
use crate::ubifs::{
    UbiBlocks, Volume,
    RawVolume,
    UbiFs, NodeType,
};

/// UBIFS Dumper 命令行参数
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 保存文件到指定目录
    #[arg(long, short = 's', value_name = "DIRECTORY")]
    savedir: Option<String>,

    /// 保留权限和时间戳
    #[arg(long, short = 'p', action = clap::ArgAction::SetTrue)]
    preserve: bool,

    /// 提取单个文件到标准输出（可重复）
    #[arg(long, short = 'c', value_name = "FILE", action = clap::ArgAction::Append)]
    cat: Vec<String>,

    /// 列出目录内容
    #[arg(long, short = 'l', action = clap::ArgAction::SetTrue)]
    listfiles: bool,

    /// 转储文件系统B树内容
    #[arg(long, short = 'd', action = clap::ArgAction::SetTrue)]
    dumptree: bool,

    /// 打印额外信息（如卷映射），可重复累加
    #[arg(long, short = 'v', action = clap::ArgAction::Count)]
    verbose: u8,

    /// 遇到异常时中止
    #[arg(long, action = clap::ArgAction::SetTrue)]
    debug: bool,

    /// 文件名编码，默认 utf-8
    #[arg(long, short = 'e', default_value = "utf-8")]
    encoding: String,

    /// 使用哪个主节点（格式 lnum:offs）
    #[arg(long, short = 'm', value_name = "MASTER_OFFSET")]
    masteroffset: Option<String>,

    /// 使用哪个根节点
    #[arg(long, short = 'R', value_name = "ROOT")]
    root: Option<String>,

    /// 原始十六进制转储整个卷，查找所有节点
    #[arg(long, action = clap::ArgAction::SetTrue)]
    rawdump: bool,

    /// 哪个卷要十六进制转储
    #[arg(long, value_name = "VOLNR")]
    volume: Option<u32>,

    /// 十六进制转储卷/leb[/ofs[/size]] 的一部分
    #[arg(long, value_name = "LEB:OFF:N")]
    hexdump: Option<String>,

    /// 将整个卷保存到指定文件
    #[arg(long, value_name = "FILENAME")]
    saveraw: Option<String>,

    /// 转储指定位置的节点
    #[arg(long, value_name = "LEB:OFF")]
    nodedump: Option<String>,

    /// 从指定偏移量解码 ubi 镜像
    #[arg(long, value_name = "OFFSET")]
    offset: Option<u64>,

    /// 要解码的 ubi 镜像大小
    #[arg(long, value_name = "LENGTH")]
    length: Option<u64>,

    /// 要使用的 ubi 镜像列表
    #[arg(value_name = "FILES")]
    files: Vec<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.files.is_empty() {
        eprintln!("错误: 必须提供至少一个UBI镜像文件");
        std::process::exit(1);
    }

    for filename in &args.files {
        println!("==> {} <==", filename);
        if let Err(e) = process_file(filename, &args) {
            if args.debug {
                eprintln!("错误: {}", e);
                std::process::exit(1);
            } else {
                eprintln!("警告: {}", e);
            }
        }
    }
    Ok(())
}

/// 根据文件类型选择处理方式
fn process_file(filename: &str, args: &Args) -> Result<()> {
    let file_path = Path::new(filename);
    if !file_path.exists() {
        return Err(UbiDumpError::ParseError(format!("文件不存在: {}", filename)).into());
    }

    if args.rawdump {
        raw_hex_dump(filename, args)?;
        return Ok(());
    }

    let mut file = File::open(filename)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;

    if magic == *b"UBI#" {
        process_blocks(filename, args)?;
    } else if magic == 0x06101831u32.to_le_bytes() {
        process_volume(Box::new(RawVolume::new(filename)?), args)?;
    } else {
        return Err(UbiDumpError::ParseError(format!("未知文件类型: {}", filename)).into());
    }
    Ok(())
}

// ── UBI 镜像处理 ──────────────────────────────────────

/// 处理 UBI 块级镜像
fn process_blocks(filename: &str, args: &Args) -> Result<()> {
    let mut blocks = UbiBlocks::new(filename)?;

    if args.verbose > 0 {
        println!("===== 块信息 =====");
        blocks.dump_vtbl();
    }

    // 原始卷保存
    if let Some(saveraw_path) = &args.saveraw {
        if let Some(volid) = args.volume {
            let mut vol = blocks.create_volume(volid)?;
            vol.save_raw(saveraw_path)?;
            println!("卷 {} 已保存到 {}", volid, saveraw_path);
        } else {
            eprintln!("--saveraw 需要 --volume <VOLNR> 指定卷");
        }
    }

    // 十六进制转储
    if let Some(hd) = &args.hexdump {
        if let Some(volid) = args.volume {
            let mut vol = blocks.create_volume(volid)?;
            let parts: Vec<&str> = hd.split(':').collect();
            if parts.len() >= 2 {
                let lnum: u32 = parts[0].parse()?;
                let offs: usize = parts[1].parse()?;
                let size: usize = if parts.len() >= 3 { parts[2].parse()? } else { 256 };
                vol.hexdump(lnum, offs, size)?;
            }
        } else {
            eprintln!("--hexdump 需要 --volume <VOLNR> 指定卷");
        }
    }

    // 节点转储
    if let Some(nd) = &args.nodedump {
        if let Some(volid) = args.volume {
            let vol = blocks.create_volume(volid)?;
            let mut fs = UbiFs::new(Box::new(vol), parse_master_offset(args)?)?;
            let parts: Vec<&str> = nd.split(':').collect();
            if parts.len() >= 2 {
                let lnum: u32 = parts[0].parse()?;
                let offs: u32 = parts[1].parse()?;
                fs.dump_node(lnum, offs)?;
            }
        } else {
            eprintln!("--nodedump 需要 --volume <VOLNR> 指定卷");
        }
    }

    // 遍历所有卷
    for volid in blocks.volume_ids() {
        let vrec = blocks.get_vrec(volid);
        let name = String::from_utf8_lossy(&vrec.name);
        if name.is_empty() {
            println!("== 卷 {} (未命名) ==", volid);
        } else {
            println!("== 卷 {}: {} ==", volid, name);
        }

        let vol = blocks.create_volume(volid)?;
        process_volume(Box::new(vol), args)?;
    }

    Ok(())
}

// ── UBIFS 卷处理 ─────────────────────────────────────

/// 处理单个 UBIFS 卷
fn process_volume(vol: Box<dyn Volume>, args: &Args) -> Result<()> {
    let master_offset = parse_master_offset(args)?;
    let mut fs = UbiFs::new(vol, master_offset)?;

    if args.verbose > 0 {
        fs.dump_fs()?;
    }

    // 转储 B 树
    if args.dumptree {
        fs.dump_tree()?;
        if args.verbose > 0
            && let Some(mst) = &fs.mst
        {
            println!("主节点项:");
            println!("  根索引: [{:03}:0x{:05x}] len={}",
                     mst.root_lnum, mst.root_offs, mst.root_len);
            println!("  日志: [{:03}]", mst.log_lnum);
            println!("  GC: [{:03}]", mst.gc_lnum);
            println!("  I头: [{:03}:0x{:05x}]", mst.ihead_lnum, mst.ihead_offs);
            println!("  空闲LEB: {}, 索引LEB: {}, LEB数: {}",
                     mst.empty_lebs, mst.idx_lebs, mst.leb_cnt);
        }
    }

    // 列出文件
    if args.listfiles {
        fs.list_files()?;
    }

    // 提取文件
    for srcfile in &args.cat {
        if args.cat.len() > 1 {
            println!("==> {} <==", srcfile);
        }

        let inode = fs.find_file(srcfile)?;
        match inode {
            Some(node) if node.get_node_type() == NodeType::Inode => {
                let ino = node.as_any().downcast_ref::<crate::ubifs::inode::UbiFsInode>()
                    .ok_or(UbiDumpError::ParseError("类型错误: 预期 inode".to_string()))?;
                let inum = ino.key.inum;
                fs.export_file(inum as u64, &mut stdout())?;
            }
            Some(_) => {
                eprintln!("错误: {} 不是一个文件", srcfile);
            }
            None => {
                eprintln!("警告: 文件未找到: {}", srcfile);
            }
        }

        if args.cat.len() > 1 {
            println!();
        }
    }

    // 保存到目录
    if let Some(dir) = &args.savedir {
        save_all_files(&mut fs, dir)?;
    }

    Ok(())
}

/// 将所有文件保存到指定目录
fn save_all_files(fs: &mut UbiFs, dir: &str) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    save_directory(fs, crate::ubifs::common::UBIFS_ROOT_INUM, dir)?;
    Ok(())
}

fn save_directory(fs: &mut UbiFs, inum: u32, path: &str) -> Result<()> {
    let entries = fs.collect_dir_entries(inum)?;
    for (name, sub_inum, type_) in entries {
        let full_path = format!("{}/{}", path, name);
        if type_ == 1 {
            // 目录
            std::fs::create_dir_all(&full_path)?;
            save_directory(fs, sub_inum as u32, &full_path)?;
        } else {
            // 文件
            let mut f = File::create(&full_path)?;
            if let Err(e) = fs.export_file(sub_inum, &mut f) {
                eprintln!("警告: 无法导出 {}: {}", full_path, e);
            }
        }
    }
    Ok(())
}

// ── 辅助函数 ──────────────────────────────────────────

/// 解析主节点偏移量参数
fn parse_master_offset(args: &Args) -> Result<Option<(u32, u32)>> {
    match &args.masteroffset {
        Some(s) => {
            let parts: Vec<&str> = s.split(':').collect();
            if parts.len() != 2 {
                return Err(UbiDumpError::ParseError(format!("无效的主节点偏移量: {}", s)).into());
            }
            Ok(Some((parts[0].parse()?, parts[1].parse()?)))
        }
        None => Ok(None),
    }
}

/// 原始十六进制转储（查找所有 UBIFS / UBI 节点并打印）
fn raw_hex_dump(filename: &str, args: &Args) -> Result<()> {
    use crate::utils::hex_dump::hex_dump;

    let mut file = File::open(filename)?;
    let file_size = file.metadata()?.len();

    let scan_size = args.length.unwrap_or(file_size) as usize;
    let offset = args.offset.unwrap_or(0);

    file.seek(std::io::SeekFrom::Start(offset))?;
    let mut data = vec![0u8; scan_size.min(1024 * 1024)]; // 最多 1MB
    let n = file.read(&mut data)?;
    data.truncate(n);

    println!("原始十六进制转储 偏移=0x{:x} 大小={}", offset, n);

    if args.verbose > 0 {
        // 详细模式：整块 hexdump
        println!("{}", hex_dump(&data, offset as usize, 16, true));
    }

    // 搜索 UBIFS 节点魔术字 0x06101831
    let magic_bytes = 0x06101831u32.to_le_bytes();
    let mut pos = 0;
    while pos + 4 <= data.len() {
        if data[pos..pos + 4] == magic_bytes {
            // 打印节点头
            let end = (pos + 64).min(data.len());
            println!("--- 发现 UBIFS 节点 偏移=0x{:x} ---", offset as usize + pos);
            println!("{}", hex_dump(&data[pos..end], offset as usize + pos, 16, true));
            pos += 4;
        } else if data[pos..pos + 4] == *b"UBI#" {
            let end = (pos + 64).min(data.len());
            println!("--- 发现 UBI EC 头 偏移=0x{:x} ---", offset as usize + pos);
            println!("{}", hex_dump(&data[pos..end], offset as usize + pos, 16, true));
            pos += 4;
        } else if data[pos..pos + 4] == *b"UBI!" {
            let end = (pos + 64).min(data.len());
            println!("--- 发现 UBI VID 头 偏移=0x{:x} ---", offset as usize + pos);
            println!("{}", hex_dump(&data[pos..end], offset as usize + pos, 16, true));
            pos += 4;
        } else {
            pos += 1;
        }
    }

    Ok(())
}
