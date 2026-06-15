use crate::error::Result;
use crate::ubifs::ec_header::UbiEcHeader;
use crate::ubifs::vid_header::UbiVidHead;
use crate::ubifs::vtbl_record::UbiVtblRecord;
use crate::ubifs::{VTBL_VOLID, UbiVolume};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Seek, SeekFrom, Read};

/// UBI 块级访问结构
pub struct UbiBlocks {
    file: File,
    /// UBI 镜像文件路径（用于后续创建卷）
    filename: String,
    /// 块大小
    pub leb_size: usize,
    /// 最大逻辑块数
    pub max_lebs: u64,
    /// 卷ID => (逻辑块号 => 物理块号)
    pub vmap: HashMap<u32, HashMap<u32, u32>>,
    /// 卷表记录
    pub vtbl: Vec<UbiVtblRecord>,
    /// 命名卷数量
    pub nr_named: u32,
}

impl UbiBlocks {
    /// 打开 UBI 镜像并扫描所有块
    pub fn new(filename: &str) -> Result<Self> {
        let mut file = File::open(filename)?;
        let file_size = file.metadata()?.len();

        let leb_size = Self::find_block_size(&mut file)?;
        let max_lebs = file_size / leb_size as u64;

        let mut blocks = Self {
            file,
            filename: filename.to_string(),
            leb_size,
            max_lebs,
            vmap: HashMap::new(),
            vtbl: Vec::new(),
            nr_named: 0,
        };

        blocks.scan_blocks()?;

        if let Some(ltab) = blocks.vmap.get(&VTBL_VOLID) {
            if let Some(lnum) = ltab.get(&0) {
                blocks.scan_vtbls(*lnum)?;
            }
        } else {
            println!("未找到卷目录，找到 {} 个物理卷", blocks.vmap.len());
        }

        println!("找到 {} 个命名卷, {} 个物理卷, 块大小=0x{:x}",
                 blocks.nr_named, blocks.vmap.len(), blocks.leb_size);

        Ok(blocks)
    }

    /// 确定 UBI 镜像的擦除块大小
    fn find_block_size(file: &mut File) -> Result<usize> {
        let mut magic = [0u8; 4];
        file.read_exact(&mut magic)?;
        if magic != *b"UBI#" {
            return Err(crate::error::UbiDumpError::ParseError(
                "不是UBI镜像: 缺少UBI#魔术数字".to_string(),
            ));
        }
        for log in 10..20 {
            let bs = 1 << log;
            file.seek(SeekFrom::Start(bs as u64))?;
            file.read_exact(&mut magic)?;
            if magic == *b"UBI#" {
                return Ok(bs);
            }
        }
        Err(crate::error::UbiDumpError::ParseError(
            "无法确定UBI镜像块大小".to_string(),
        ))
    }

    /// 扫描所有物理块，构建 vmap
    fn scan_blocks(&mut self) -> Result<()> {
        for lnum in 0..self.max_lebs {
            let lnum = lnum as u32;
            let ec_data = self.read_block(lnum, 0, UbiEcHeader::HDR_SIZE)?;
            if let Ok(ec) = UbiEcHeader::parse(&ec_data)
                && let Ok(vid) = UbiVidHead::parse(&self.read_block(lnum, ec.vid_hdr_ofs as usize, UbiVidHead::HDR_SIZE)?)
            {
                self.vmap
                    .entry(vid.vol_id)
                    .or_default()
                    .insert(vid.lnum, lnum);
            }
        }
        Ok(())
    }

    /// 解析卷表（VTBL）记录
    fn scan_vtbls(&mut self, lnum: u32) -> Result<()> {
        let ec = UbiEcHeader::parse(&self.read_block(lnum, 0, UbiEcHeader::HDR_SIZE)?)?;
        let _vid = UbiVidHead::parse(&self.read_block(lnum, ec.vid_hdr_ofs as usize, UbiVidHead::HDR_SIZE)?)?;

        self.vtbl = Vec::with_capacity(128);
        self.nr_named = 0;
        for i in 0..128 {
            let off = ec.data_ofs as usize + i * UbiVtblRecord::RECORD_SIZE;
            let vrec = UbiVtblRecord::parse(&self.read_block(lnum, off, UbiVtblRecord::RECORD_SIZE)?)?;
            let empty = vrec.is_empty();
            self.vtbl.push(vrec);
            if !empty {
                self.nr_named += 1;
            }
        }
        Ok(())
    }

    /// 读取物理块中指定位置的数据
    pub fn read_block(&mut self, lnum: u32, offset: usize, size: usize) -> Result<Vec<u8>> {
        let file_offset = (lnum as u64) * self.leb_size as u64 + offset as u64;
        self.file.seek(SeekFrom::Start(file_offset))?;
        let mut data = vec![0u8; size];
        self.file.read_exact(&mut data)?;
        Ok(data)
    }

    /// 获取所有有效的卷ID（VTBL 中非空的命名卷 + vmap 中其他物理卷）
    pub fn volume_ids(&self) -> Vec<u32> {
        let vtbl_len = self.vtbl.len() as u32;
        let mut ids: Vec<u32> = (0..128u32)
            .filter(|&i| i < vtbl_len && !self.vtbl[i as usize].is_empty())
            .collect();
        for &vid in self.vmap.keys() {
            if vid != VTBL_VOLID && !ids.contains(&vid) {
                ids.push(vid);
            }
        }
        ids
    }

    /// 获取指定卷ID的VTBL记录引用
    pub fn get_vrec(&self, volid: u32) -> &UbiVtblRecord {
        &self.vtbl[volid as usize]
    }

    /// 为指定卷ID创建 UbiVolume 实例
    pub fn create_volume(&mut self, vol_id: u32) -> Result<UbiVolume> {
        // 重新打开文件（UbiVolume 需要独立的 File 句柄）
        let file = File::open(&self.filename)
            .map_err(|e| crate::error::UbiDumpError::ParseError(format!("无法重新打开镜像文件: {}", e)))?;

        // 确定 data_ofs：读取该卷第一个块的 EC 头
        let l2p = self.vmap.get(&vol_id)
            .ok_or(crate::error::UbiDumpError::VolumeNotFound(vol_id))?
            .clone();
        let first_phys = *l2p.values().next().ok_or(crate::error::UbiDumpError::VolumeNotFound(vol_id))?;

        let ec = UbiEcHeader::parse(&self.read_block(first_phys, 0, UbiEcHeader::HDR_SIZE)?)?;
        let data_ofs = ec.data_ofs as usize;

        Ok(UbiVolume::new(file, self.leb_size, data_ofs, vol_id, l2p))
    }

    /// 转储卷表信息
    pub fn dump_vtbl(&self) {
        for (i, vrec) in self.vtbl.iter().enumerate() {
            if !vrec.is_empty() {
                println!("  卷 {}: {}", i, vrec);
            }
        }
        for (volid, lmap) in &self.vmap {
            println!("卷 {}: {} 个LEB", volid, lmap.len());
        }
    }
}
