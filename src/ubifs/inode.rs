use crate::error::{UbiDumpError, Result};
use std::io::Read;
use crate::utils::decompress::{CompressionType, decompress};
use crate::ubifs::{common::{NodeType, InodeType}, node::UbiFsCommonHeader, node::UbiFsNode, key::Key};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

/// UBIFS inode节点
#[derive(Debug, Clone)]
pub struct UbiFsInode {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 键
    pub key: Key,
    /// 创建序列号
    pub creat_sqnum: u64,
    /// 大小
    pub size: u64,
    /// 访问时间（秒）
    pub atime_sec: u64,
    /// 修改时间（秒）
    pub mtime_sec: u64,
    /// 改变时间（秒）
    pub ctime_sec: u64,
    /// 访问时间（纳秒）
    pub atime_nsec: u32,
    /// 修改时间（纳秒）
    pub mtime_nsec: u32,
    /// 改变时间（纳秒）
    pub ctime_nsec: u32,
    /// 链接数
    pub nlink: u32,
    /// UID
    pub uid: u32,
    /// GID
    pub gid: u32,
    /// 模式
    pub mode: u32,
    /// 标志
    pub flags: u32,
    /// 数据长度
    pub data_len: u32,
    /// 扩展属性计数
    pub xattr_cnt: u32,
    /// 扩展属性大小
    pub xattr_size: u32,
    /// 扩展属性名称
    pub xattr_names: u32,
    /// 压缩类型
    pub compr_type: u16,
    /// 数据
    pub data: Vec<u8>,
}

impl UbiFsInode {
    /// 创建新的空inode节点
    pub fn new() -> Self {
        Self {
            hdr: None,
            key: Key::new(0, crate::ubifs::common::KeyType::Inode, 0),
            creat_sqnum: 0,
            size: 0,
            atime_sec: 0,
            mtime_sec: 0,
            ctime_sec: 0,
            atime_nsec: 0,
            mtime_nsec: 0,
            ctime_nsec: 0,
            nlink: 0,
            uid: 0,
            gid: 0,
            mode: 0,
            flags: 0,
            data_len: 0,
            xattr_cnt: 0,
            xattr_size: 0,
            xattr_names: 0,
            compr_type: 0,
            data: Vec::new(),
        }
    }

    /// inode头大小
    pub const HDR_SIZE: usize = 16 + 5*8 + 11*4 + 2*4 + 28;

    /// 获取inode类型
    pub fn nodetype(&self) -> InodeType {
        InodeType::from_mode(self.mode).unwrap_or(InodeType::Regular)
    }
}

impl UbiFsNode for UbiFsInode {
    fn get_node_type(&self) -> NodeType {
        NodeType::Inode
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("inode节点数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取键
        let mut key_bytes = [0u8; 16];
        cursor.read_exact(&mut key_bytes)?;
        let key = match Key::unpack(&key_bytes) {
            Some(key) => key,
            None => return Err(UbiDumpError::ParseError("无效的inode键".to_string())),
        };
        self.key = key;

        // 读取创建序列号、大小、访问时间、修改时间、改变时间
        self.creat_sqnum = cursor.read_u64::<LittleEndian>()?;
        self.size = cursor.read_u64::<LittleEndian>()?;
        self.atime_sec = cursor.read_u64::<LittleEndian>()?;
        self.ctime_sec = cursor.read_u64::<LittleEndian>()?;
        self.mtime_sec = cursor.read_u64::<LittleEndian>()?;

        // 读取纳秒级时间戳
        self.atime_nsec = cursor.read_u32::<LittleEndian>()?;
        self.ctime_nsec = cursor.read_u32::<LittleEndian>()?;
        self.mtime_nsec = cursor.read_u32::<LittleEndian>()?;

        // 读取链接数、UID、GID、模式、标志、数据长度、扩展属性计数、扩展属性大小
        self.nlink = cursor.read_u32::<LittleEndian>()?;
        self.uid = cursor.read_u32::<LittleEndian>()?;
        self.gid = cursor.read_u32::<LittleEndian>()?;
        self.mode = cursor.read_u32::<LittleEndian>()?;
        self.flags = cursor.read_u32::<LittleEndian>()?;
        self.data_len = cursor.read_u32::<LittleEndian>()?;
        self.xattr_cnt = cursor.read_u32::<LittleEndian>()?;
        self.xattr_size = cursor.read_u32::<LittleEndian>()?;

        // 跳过4字节保留字段
        cursor.set_position(cursor.position() + 4);

        // 读取扩展属性名称和压缩类型
        self.xattr_names = cursor.read_u32::<LittleEndian>()?;
        self.compr_type = cursor.read_u16::<LittleEndian>()?;

        // 跳过26字节保留字段
        cursor.set_position(Self::HDR_SIZE as u64);

        // 读取数据
        let data_len = self.data_len as usize;
        if cursor.position() + data_len as u64 > data.len() as u64 {
            return Err(UbiDumpError::ParseError(
                format!("inode数据不足: 预期 {} 字节, 实际 {} 字节", data_len, data.len() - cursor.position() as usize)
            ));
        }

        let mut data_buffer = vec![0u8; data_len];
        cursor.read_exact(&mut data_buffer)?;

        // 根据压缩类型解压缩数据
        let compression_type = match CompressionType::from_u8(self.compr_type as u8) {
            Some(typ) => typ,
            None => return Err(UbiDumpError::ParseError(format!("无效的压缩类型: {}", self.compr_type))),
        };

        // 对于inode节点，数据通常是未压缩的，或者是符号链接的目标路径
        self.data = match compression_type {
            CompressionType::None => data_buffer,
            _ => decompress(&data_buffer, data_len, compression_type)?,
        };

        // 验证数据大小
        if self.data.len() != data_len {
            return Err(UbiDumpError::ParseError(
                format!("inode数据大小不匹配: 预期 {} 字节, 实际 {} 字节", data_len, self.data.len())
            ));
        }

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

impl std::fmt::Display for UbiFsInode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let typ = self.nodetype();
        let typestr = match typ {
            InodeType::Fifo => "FIFO",
            InodeType::CharDev => "CHAR",
            InodeType::Directory => "DIRENT",
            InodeType::BlockDev => "BLOCK",
            InodeType::Regular => "FILE",
            InodeType::Symlink => "LINK",
            InodeType::Socket => "SOCK",
        };

        write!(f, "INODE: key={}, sq={:04x}, size={:5}, n={:3}, uid:gid={}:{}, mode={:06o}, fl={:x}, dl={:3}, ",
               self.key, self.creat_sqnum, self.size, self.nlink, self.uid, self.gid,
               self.mode, self.flags, self.data_len)?;
        write!(f, "xattr={}:{}, xanames={}, comp={} -- {}",
               self.xattr_cnt, self.xattr_size, self.xattr_names, self.compr_type, typestr)?;

        // 如果是符号链接，显示链接目标
        if typ == InodeType::Symlink {
            write!(f, ": {:?}", self.data)?;
        }

        Ok(())
    }
}
