use crate::error::{UbiDumpError, Result};
use std::io::Read;
use crate::ubifs::{common::NodeType, node::UbiFsCommonHeader, node::UbiFsNode, key::Key};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

/// UBIFS 目录项节点
#[derive(Debug, Clone)]
pub struct UbiFsDirEntry {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 键
    pub key: Key,
    /// inode号
    pub inum: u64,
    /// 类型
    pub type_: u8,
    /// 名称长度
    pub name_len: u16,
    /// 名称
    pub name: Vec<u8>,
}

impl UbiFsDirEntry {
    /// 创建新的空目录项节点
    pub fn new() -> Self {
        Self {
            hdr: None,
            key: Key::new(0, crate::ubifs::common::KeyType::DirEntry, 0),
            inum: 0,
            type_: 0,
            name_len: 0,
            name: Vec::new(),
        }
    }

    /// 目录项节点头大小
    pub const HDR_SIZE: usize = 30;
}

impl UbiFsNode for UbiFsDirEntry {
    fn get_node_type(&self) -> NodeType {
        NodeType::DirEntry
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("目录项节点数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取键
        let mut key_bytes = [0u8; 16];
        cursor.read_exact(&mut key_bytes)?;
        let key = match Key::unpack(&key_bytes) {
            Some(key) => key,
            None => return Err(UbiDumpError::ParseError("无效的目录项键".to_string())),
        };
        self.key = key;

        // 读取inode号
        self.inum = cursor.read_u64::<LittleEndian>()?;

        // 跳过1字节保留字段
        cursor.set_position(cursor.position() + 1);

        // 读取类型和名称长度
        self.type_ = cursor.read_u8()?;
        self.name_len = cursor.read_u16::<LittleEndian>()?;

        // 跳过4字节保留字段
        cursor.set_position(cursor.position() + 4);

        // 读取名称
        let name_len = self.name_len as usize;
        if cursor.position() + name_len as u64 > data.len() as u64 {
            return Err(UbiDumpError::ParseError(
                format!("目录项名称数据不足: 预期 {} 字节, 实际 {} 字节", name_len, data.len() - cursor.position() as usize)
            ));
        }

        let mut name_buffer = vec![0u8; name_len];
        cursor.read_exact(&mut name_buffer)?;
        self.name = name_buffer;

        // 验证名称长度
        if self.name.len() != name_len {
            return Err(UbiDumpError::ParseError(
                format!("目录项名称长度不匹配: 预期 {} 字节, 实际 {} 字节", name_len, self.name.len())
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

impl std::fmt::Display for UbiFsDirEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let typenames = ["reg", "dir", "lnk", "blk", "chr", "fifo", "sock"];
        let typename = if self.type_ < typenames.len() as u8 {
            typenames[self.type_ as usize]
        } else {
            "unknown"
        };

        write!(f, "DIRENT: key={}, inum={:05}, type={}:{} -- {:?}",
               self.key, self.inum, self.type_, typename, self.name)
    }
}
