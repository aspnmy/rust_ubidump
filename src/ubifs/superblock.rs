use crate::error::{UbiDumpError, Result};
use std::io::Read;
use crate::ubifs::{common::NodeType, node::UbiFsCommonHeader, node::UbiFsNode};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

#[derive(Debug, Clone)]
/// UBIFS 超级块
pub struct UbiFsSuperblock {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 键哈希类型
    pub key_hash: u8,
    /// 键格式
    pub key_fmt: u8,
    /// 标志
    pub flags: u32,
    /// 最小I/O大小
    pub min_io_size: u32,
    /// LEB大小
    pub leb_size: u32,
    /// LEB数量
    pub leb_cnt: u32,
    /// 最大LEB数量
    pub max_leb_cnt: u32,
    /// 最大BUD字节数
    pub max_bud_bytes: u64,
    /// 日志LEB数量
    pub log_lebs: u32,
    /// LPT LEB数量
    pub lpt_lebs: u32,
    /// ORPH LEB数量
    pub orph_lebs: u32,
    /// JHEAD数量
    pub jhead_cnt: u32,
    /// 扇出数
    pub fanout: u32,
    /// LSave数量
    pub lsave_cnt: u32,
    /// 格式版本
    pub fmt_version: u32,
    /// 默认压缩类型
    pub default_compr: u16,
    /// 保留UID
    pub rp_uid: u32,
    /// 保留GID
    pub rp_gid: u32,
    /// 保留大小
    pub rp_size: u64,
    /// 时间粒度
    pub time_gran: u32,
    /// UUID
    pub uuid: [u8; 16],
    /// RO兼容版本
    pub ro_compat_version: u32,
}

impl UbiFsSuperblock {
    /// 创建新的空超级块
    pub fn new() -> Self {
        Self {
            hdr: None,
            key_hash: 0,
            key_fmt: 0,
            flags: 0,
            min_io_size: 0,
            leb_size: 0,
            leb_cnt: 0,
            max_leb_cnt: 0,
            max_bud_bytes: 0,
            log_lebs: 0,
            lpt_lebs: 0,
            orph_lebs: 0,
            jhead_cnt: 0,
            fanout: 0,
            lsave_cnt: 0,
            fmt_version: 0,
            default_compr: 0,
            rp_uid: 0,
            rp_gid: 0,
            rp_size: 0,
            time_gran: 0,
            uuid: [0u8; 16],
            ro_compat_version: 0,
        }
    }

    /// 超级块头大小
    pub const HDR_SIZE: usize = 112;
}

impl UbiFsNode for UbiFsSuperblock {
    fn get_node_type(&self) -> NodeType {
        NodeType::Superblock
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("超级块数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 跳过2字节保留字段
        cursor.set_position(2);

        // 读取键哈希类型和键格式
        self.key_hash = cursor.read_u8()?;
        self.key_fmt = cursor.read_u8()?;

        // 读取标志、最小I/O大小、LEB大小、LEB数量、最大LEB数量
        self.flags = cursor.read_u32::<LittleEndian>()?;
        self.min_io_size = cursor.read_u32::<LittleEndian>()?;
        self.leb_size = cursor.read_u32::<LittleEndian>()?;
        self.leb_cnt = cursor.read_u32::<LittleEndian>()?;
        self.max_leb_cnt = cursor.read_u32::<LittleEndian>()?;

        // 读取最大BUD字节数
        self.max_bud_bytes = cursor.read_u64::<LittleEndian>()?;

        // 读取日志LEB数量、LPT LEB数量、ORPH LEB数量、JHEAD数量、扇出数、LSave数量
        self.log_lebs = cursor.read_u32::<LittleEndian>()?;
        self.lpt_lebs = cursor.read_u32::<LittleEndian>()?;
        self.orph_lebs = cursor.read_u32::<LittleEndian>()?;
        self.jhead_cnt = cursor.read_u32::<LittleEndian>()?;
        self.fanout = cursor.read_u32::<LittleEndian>()?;
        self.lsave_cnt = cursor.read_u32::<LittleEndian>()?;

        // 读取格式版本和默认压缩类型
        self.fmt_version = cursor.read_u32::<LittleEndian>()?;
        self.default_compr = cursor.read_u16::<LittleEndian>()?;

        // 跳过2字节保留字段
        cursor.set_position(66);

        // 读取保留UID、GID和大小
        self.rp_uid = cursor.read_u32::<LittleEndian>()?;
        self.rp_gid = cursor.read_u32::<LittleEndian>()?;
        self.rp_size = cursor.read_u64::<LittleEndian>()?;

        // 读取时间粒度、UUID和RO兼容版本
        self.time_gran = cursor.read_u32::<LittleEndian>()?;
        cursor.read_exact(&mut self.uuid)?;
        self.ro_compat_version = cursor.read_u32::<LittleEndian>()?;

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

impl std::fmt::Display for UbiFsSuperblock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SUPER: kh:{}, fmt:{}, flags:0x{:x}, minio:{}, lebsize:0x{:x}, lebcount:{}, maxleb:{}, ",
               self.key_hash, self.key_fmt, self.flags, self.min_io_size, self.leb_size,
               self.leb_cnt, self.max_leb_cnt)?;
        write!(f, "maxbud:{}, loglebs:{}, lptlebs:{}, orphlebs:{}, jheads:{}, fanout:{}, lsave:{}, ",
               self.max_bud_bytes, self.log_lebs, self.lpt_lebs, self.orph_lebs, self.jhead_cnt,
               self.fanout, self.lsave_cnt)?;
        write!(f, "fmt=v{}, compr:{}, rp:{}:{}, rpsize:{}, timegran:{}, uuid:{:x}{:x}, rocompat:{}",
               self.fmt_version, self.default_compr, self.rp_uid, self.rp_gid, self.rp_size,
               self.time_gran, u64::from_le_bytes(self.uuid[0..8].try_into().unwrap()),
               u64::from_le_bytes(self.uuid[8..16].try_into().unwrap()), self.ro_compat_version)
    }
}
