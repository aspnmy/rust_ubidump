use crate::error::{UbiDumpError, Result};
use crate::utils::crc::crc32_jamcrc;
use crate::ubifs::{common::NodeType, common::UBIFS_NODE_MAGIC, superblock::UbiFsSuperblock, master::UbiFsMaster, inode::UbiFsInode, data::UbiFsData, dir_entry::UbiFsDirEntry, index::UbiFsIndex};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

#[derive(Debug, Clone)]
/// UBIFS 节点公共头
pub struct UbiFsCommonHeader {
    /// 魔术数字
    pub _magic: u32,
    /// CRC校验值
    pub crc: u32,
    /// 序列号
    pub _sqnum: u64,
    /// 节点长度
    pub len: u32,
    /// 节点类型
    pub node_type: NodeType,
    /// 组类型
    pub _group_type: u8,
    /// 逻辑块号
    pub lnum: u32,
    /// 块内偏移量
    pub offs: u32,
}

impl UbiFsCommonHeader {
    /// 节点头大小
    pub const HDR_SIZE: usize = 24;
    
    /// 解析二进制数据为节点头
    ///
    /// # 参数
    /// * `data` - 要解析的二进制数据
    ///
    /// # 返回值
    /// 解析后的节点头
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("节点头数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }
        
        let mut cursor = Cursor::new(data);
        
        // 读取魔术数字
        let magic = cursor.read_u32::<LittleEndian>()?;
        if magic != UBIFS_NODE_MAGIC {
            return Err(UbiDumpError::MagicError {
                expected: UBIFS_NODE_MAGIC,
                actual: magic,
            });
        }
        
        // 读取CRC
        let crc = cursor.read_u32::<LittleEndian>()?;
        
        // 读取序列号
        let sqnum = cursor.read_u64::<LittleEndian>()?;
        
        // 读取节点长度
        let len = cursor.read_u32::<LittleEndian>()?;
        
        // 读取节点类型
        let node_type = cursor.read_u8()?;
        let node_type = match NodeType::from_u8(node_type) {
            Some(typ) => typ,
            None => return Err(UbiDumpError::ParseError(
                format!("无效节点类型: {}", node_type)
            )),
        };
        
        // 读取组类型
        let group_type = cursor.read_u8()?;
        
        // 跳过2字节保留字段
        cursor.set_position(cursor.position() + 2);
        
        Ok(Self {
            _magic: magic,
            crc,
            _sqnum: sqnum,
            len,
            node_type,
            _group_type: group_type,
            lnum: 0, // 由调用者设置
            offs: 0, // 由调用者设置
        })
    }
    
    /// 创建节点对象
    ///
    /// # 返回值
    /// 对应的节点对象
    pub fn get_node(&self) -> Result<Box<dyn UbiFsNode>> {
        let node: Box<dyn UbiFsNode> = match self.node_type {
            NodeType::Inode => Box::new(UbiFsInode::new()),
            NodeType::Data => Box::new(UbiFsData::new()),
            NodeType::DirEntry => Box::new(UbiFsDirEntry::new()),
            NodeType::Superblock => Box::new(UbiFsSuperblock::new()),
            NodeType::Master => Box::new(UbiFsMaster::new()),
            NodeType::Index => Box::new(UbiFsIndex::new()),
            _ => return Err(UbiDumpError::NotImplemented(
                format!("节点类型 {} 尚未实现", self.node_type as u8)
            )),
        };
        
        Ok(node)
    }
    
    /// 验证CRC
    ///
    /// # 参数
    /// * `data` - 节点数据（包括头）
    ///
    /// # 返回值
    /// 验证结果
    pub fn verify_crc(&self, data: &[u8]) -> Result<()> {
        if data.len() < self.len as usize {
            return Err(UbiDumpError::ParseError(
                format!("节点数据不足: 预期 {} 字节, 实际 {} 字节", self.len, data.len())
            ));
        }
        
        // CRC覆盖从sqnum开始的数据
        let crc_data = &data[8..self.len as usize];
        let computed_crc = crc32_jamcrc(crc_data);
        
        if computed_crc != self.crc {
            return Err(UbiDumpError::CrcError {
                expected: self.crc,
                actual: computed_crc,
            });
        }
        
        Ok(())
    }
}

use std::any::Any;
use std::fmt::Display;

/// UBIFS 节点接口
pub trait UbiFsNode: Any + Display {
    /// 获取节点类型
    fn get_node_type(&self) -> NodeType;

    /// 解析节点数据
    ///
    /// # 参数
    /// * `data` - 要解析的节点数据
    ///
    /// # 返回值
    /// 解析结果
    fn parse(&mut self, data: &[u8]) -> Result<()>;

    /// 设置节点头
    ///
    /// # 参数
    /// * `hdr` - 节点头
    fn set_header(&mut self, hdr: UbiFsCommonHeader);

    /// 获取节点头
    fn get_header(&self) -> Option<&UbiFsCommonHeader>;

    /// 将节点转换为Any类型，以便downcast
    fn as_any(&self) -> &dyn Any;
}

/// 节点类型枚举实现Display
impl std::fmt::Display for NodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeType::Inode => write!(f, "Inode"),
            NodeType::Data => write!(f, "Data"),
            NodeType::DirEntry => write!(f, "DirEntry"),
            NodeType::Xattr => write!(f, "Xattr"),
            NodeType::Truncation => write!(f, "Truncation"),
            NodeType::Padding => write!(f, "Padding"),
            NodeType::Superblock => write!(f, "Superblock"),
            NodeType::Master => write!(f, "Master"),
            NodeType::LebRef => write!(f, "LebRef"),
            NodeType::Index => write!(f, "Index"),
            NodeType::CommitStart => write!(f, "CommitStart"),
            NodeType::Orphan => write!(f, "Orphan"),
        }
    }
}
