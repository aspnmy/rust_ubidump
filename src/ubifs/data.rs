use crate::error::{UbiDumpError, Result};
use std::io::Read;
use crate::utils::decompress::{CompressionType, decompress};
use crate::ubifs::{common::NodeType, node::UbiFsCommonHeader, node::UbiFsNode, key::Key};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

/// UBIFS 数据节点
#[derive(Debug, Clone)]
pub struct UbiFsData {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 键
    pub key: Key,
    /// 大小
    pub size: u32,
    /// 压缩类型
    pub compr_type: u16,
    /// 数据
    pub data: Vec<u8>,
}

impl UbiFsData {
    /// 创建新的空数据节点
    pub fn new() -> Self {
        Self {
            hdr: None,
            key: Key::new(0, crate::ubifs::common::KeyType::Data, 0),
            size: 0,
            compr_type: 0,
            data: Vec::new(),
        }
    }

    /// 数据节点头大小
    pub const HDR_SIZE: usize = 24;
}

impl UbiFsNode for UbiFsData {
    fn get_node_type(&self) -> NodeType {
        NodeType::Data
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("数据节点数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取键
        let mut key_bytes = [0u8; 16];
        cursor.read_exact(&mut key_bytes)?;
        let key = match Key::unpack(&key_bytes) {
            Some(key) => key,
            None => return Err(UbiDumpError::ParseError("无效的数据节点键".to_string())),
        };
        self.key = key;

        // 读取大小和压缩类型
        self.size = cursor.read_u32::<LittleEndian>()?;
        self.compr_type = cursor.read_u16::<LittleEndian>()?;

        // 跳过2字节保留字段
        cursor.set_position(cursor.position() + 2);

        // 读取压缩数据
        let compressed_data_len = data.len() - Self::HDR_SIZE;
        let mut compressed_data = vec![0u8; compressed_data_len];
        cursor.read_exact(&mut compressed_data)?;

        // 根据压缩类型解压缩数据
        let compression_type = match CompressionType::from_u8(self.compr_type as u8) {
            Some(typ) => typ,
            None => return Err(UbiDumpError::ParseError(format!("无效的压缩类型: {}", self.compr_type))),
        };

        self.data = decompress(&compressed_data, self.size as usize, compression_type)?;

        // 验证数据大小
        if self.data.len() != self.size as usize {
            return Err(UbiDumpError::ParseError(
                format!("数据节点数据大小不匹配: 预期 {} 字节, 实际 {} 字节", self.size, self.data.len())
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

impl std::fmt::Display for UbiFsData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DATA: key={}, size={}, comp={}",
               self.key, self.size, self.compr_type)
    }
}
