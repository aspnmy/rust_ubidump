use crate::error::{UbiDumpError, Result};
use crate::ubifs::{common::NodeType, node::UbiFsCommonHeader, node::UbiFsNode};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

#[derive(Debug, Clone)]
/// UBIFS 主节点
pub struct UbiFsMaster {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 最高inode号
    pub highest_inum: u64,
    /// 提交编号
    pub cmt_no: u64,
    /// 标志
    pub flags: u32,
    /// 日志逻辑块号
    pub log_lnum: u32,
    /// 根节点逻辑块号
    pub root_lnum: u32,
    /// 根节点偏移量
    pub root_offs: u32,
    /// 根节点长度
    pub root_len: u32,
    /// GC逻辑块号
    pub gc_lnum: u32,
    /// IHEAD逻辑块号
    pub ihead_lnum: u32,
    /// IHEAD偏移量
    pub ihead_offs: u32,
    /// 索引大小
    pub index_size: u64,
    /// 总空闲空间
    pub total_free: u64,
    /// 总脏空间
    pub total_dirty: u64,
    /// 总已用空间
    pub total_used: u64,
    /// 总死亡空间
    pub total_dead: u64,
    /// 总暗空间
    pub total_dark: u64,
    /// LPT逻辑块号
    pub lpt_lnum: u32,
    /// LPT偏移量
    pub lpt_offs: u32,
    /// NHEAD逻辑块号
    pub nhead_lnum: u32,
    /// NHEAD偏移量
    pub nhead_offs: u32,
    /// LTab逻辑块号
    pub ltab_lnum: u32,
    /// LTab偏移量
    pub ltab_offs: u32,
    /// LSave逻辑块号
    pub lsave_lnum: u32,
    /// LSave偏移量
    pub lsave_offs: u32,
    /// LScan逻辑块号
    pub lscan_lnum: u32,
    /// 空闲LEB数量
    pub empty_lebs: u32,
    /// 索引LEB数量
    pub idx_lebs: u32,
    /// LEB数量
    pub leb_cnt: u32,
}

impl UbiFsMaster {
    /// 创建新的空主节点
    pub fn new() -> Self {
        Self {
            hdr: None,
            highest_inum: 0,
            cmt_no: 0,
            flags: 0,
            log_lnum: 0,
            root_lnum: 0,
            root_offs: 0,
            root_len: 0,
            gc_lnum: 0,
            ihead_lnum: 0,
            ihead_offs: 0,
            index_size: 0,
            total_free: 0,
            total_dirty: 0,
            total_used: 0,
            total_dead: 0,
            total_dark: 0,
            lpt_lnum: 0,
            lpt_offs: 0,
            nhead_lnum: 0,
            nhead_offs: 0,
            ltab_lnum: 0,
            ltab_offs: 0,
            lsave_lnum: 0,
            lsave_offs: 0,
            lscan_lnum: 0,
            empty_lebs: 0,
            idx_lebs: 0,
            leb_cnt: 0,
        }
    }

    /// 主节点头大小
    pub const HDR_SIZE: usize = 128;
}

impl UbiFsNode for UbiFsMaster {
    fn get_node_type(&self) -> NodeType {
        NodeType::Master
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("主节点数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取最高inode号和提交编号
        self.highest_inum = cursor.read_u64::<LittleEndian>()?;
        self.cmt_no = cursor.read_u64::<LittleEndian>()?;

        // 读取标志、日志逻辑块号、根节点逻辑块号、根节点偏移量、根节点长度、GC逻辑块号、IHEAD逻辑块号、IHEAD偏移量
        self.flags = cursor.read_u32::<LittleEndian>()?;
        self.log_lnum = cursor.read_u32::<LittleEndian>()?;
        self.root_lnum = cursor.read_u32::<LittleEndian>()?;
        self.root_offs = cursor.read_u32::<LittleEndian>()?;
        self.root_len = cursor.read_u32::<LittleEndian>()?;
        self.gc_lnum = cursor.read_u32::<LittleEndian>()?;
        self.ihead_lnum = cursor.read_u32::<LittleEndian>()?;
        self.ihead_offs = cursor.read_u32::<LittleEndian>()?;

        // 读取索引大小、总空闲空间、总脏空间、总已用空间、总死亡空间、总暗空间
        self.index_size = cursor.read_u64::<LittleEndian>()?;
        self.total_free = cursor.read_u64::<LittleEndian>()?;
        self.total_dirty = cursor.read_u64::<LittleEndian>()?;
        self.total_used = cursor.read_u64::<LittleEndian>()?;
        self.total_dead = cursor.read_u64::<LittleEndian>()?;
        self.total_dark = cursor.read_u64::<LittleEndian>()?;

        // 读取LPT逻辑块号、LPT偏移量、NHEAD逻辑块号、NHEAD偏移量、LTab逻辑块号、LTab偏移量、LSave逻辑块号、LSave偏移量
        self.lpt_lnum = cursor.read_u32::<LittleEndian>()?;
        self.lpt_offs = cursor.read_u32::<LittleEndian>()?;
        self.nhead_lnum = cursor.read_u32::<LittleEndian>()?;
        self.nhead_offs = cursor.read_u32::<LittleEndian>()?;
        self.ltab_lnum = cursor.read_u32::<LittleEndian>()?;
        self.ltab_offs = cursor.read_u32::<LittleEndian>()?;
        self.lsave_lnum = cursor.read_u32::<LittleEndian>()?;
        self.lsave_offs = cursor.read_u32::<LittleEndian>()?;

        // 读取LScan逻辑块号、空闲LEB数量、索引LEB数量、LEB数量
        self.lscan_lnum = cursor.read_u32::<LittleEndian>()?;
        self.empty_lebs = cursor.read_u32::<LittleEndian>()?;
        self.idx_lebs = cursor.read_u32::<LittleEndian>()?;
        self.leb_cnt = cursor.read_u32::<LittleEndian>()?;

        Ok(())
    }

    fn set_header(&mut self, hdr: UbiFsCommonHeader) {
        self.hdr = Some(hdr);
    }

    fn get_header(&self) -> Option<&UbiFsCommonHeader> {
        self.hdr.as_ref()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl std::fmt::Display for UbiFsMaster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MST: max_inum:{:05}, cmtno:{}, flags:0x{:x}, loglnum:[{:03}], root:[{:03}:0x{:05x}], rootlen:{}, ",
               self.highest_inum, self.cmt_no, self.flags, self.log_lnum,
               self.root_lnum, self.root_offs, self.root_len)?;
        write!(f, "gc_lnum:[{:03}], ihead:[{:03}:0x{:05x}], ixsize:{}, ",
               self.gc_lnum, self.ihead_lnum, self.ihead_offs,
               self.index_size)?;
        write!(f, "total(free:{}, dirty:{}, used:{}, dead:{}, dark:{}), ",
               self.total_free, self.total_dirty, self.total_used, self.total_dead,
               self.total_dark)?;
        write!(f, "lpt:[{:03}:0x{:05x}], nhead:[{:03}:0x{:05x}], ltab:[{:03}:0x{:05x}], ",
               self.lpt_lnum, self.lpt_offs, self.nhead_lnum, self.nhead_offs,
               self.ltab_lnum, self.ltab_offs)?;
        write!(f, "lsave:[{:03}:0x{:05x}], lscan:[{:03}], empty:{}, idx:{}, nleb:{}",
               self.lsave_lnum, self.lsave_offs, self.lscan_lnum,
               self.empty_lebs, self.idx_lebs, self.leb_cnt)
    }
}
