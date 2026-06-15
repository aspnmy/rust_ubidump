use crate::error::{UbiDumpError, Result};
use std::io::Read;
use crate::ubifs::{common::NodeType, node::UbiFsCommonHeader, node::UbiFsNode, key::Key};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

#[derive(Debug, Clone)]
/// UBIFS 索引分支
pub struct Branch {
    /// 逻辑块号
    pub lnum: u32,
    /// 偏移量
    pub offs: u32,
    /// 长度
    pub len: u32,
    /// 键
    pub key: Key,
}

impl Branch {
    /// 分支大小
    pub const BRANCH_SIZE: usize = 20;

    /// 解析二进制数据为分支
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < Self::BRANCH_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("分支数据不足: 预期 {} 字节, 实际 {} 字节", Self::BRANCH_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取逻辑块号、偏移量、长度
        let lnum = cursor.read_u32::<LittleEndian>()?;
        let offs = cursor.read_u32::<LittleEndian>()?;
        let len = cursor.read_u32::<LittleEndian>()?;

        // 读取键
        let mut key_bytes = [0u8; 8];
        cursor.read_exact(&mut key_bytes)?;
        let key = match Key::unpack(&key_bytes) {
            Some(key) => key,
            None => return Err(UbiDumpError::ParseError("无效的分支键".to_string())),
        };

        Ok(Self {
            lnum,
            offs,
            len,
            key,
        })
    }
}

impl std::fmt::Display for Branch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BRANCH: ref=[{:03}:0x{:05x}] len={:4} -- key={}",
               self.lnum, self.offs, self.len, self.key)
    }
}

/// UBIFS 索引节点[derive(Debug, Clone)]
#[derive(Debug, Clone)]
pub struct UbiFsIndex {
    /// 节点头
    pub hdr: Option<UbiFsCommonHeader>,
    /// 子节点数量
    pub child_cnt: u16,
    /// 层级
    pub level: u16,
    /// 分支
    pub branches: Vec<Branch>,
}

impl UbiFsIndex {
    /// 创建新的空索引节点
    pub fn new() -> Self {
        Self {
            hdr: None,
            child_cnt: 0,
            level: 0,
            branches: Vec::new(),
        }
    }

    /// 索引节点头大小
    pub const HDR_SIZE: usize = 4;
}

impl UbiFsNode for UbiFsIndex {
    fn get_node_type(&self) -> NodeType {
        NodeType::Index
    }

    fn parse(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < Self::HDR_SIZE {
            return Err(UbiDumpError::ParseError(
                format!("索引节点数据不足: 预期 {} 字节, 实际 {} 字节", Self::HDR_SIZE, data.len())
            ));
        }

        let mut cursor = Cursor::new(data);

        // 读取子节点数量和层级
        self.child_cnt = cursor.read_u16::<LittleEndian>()?;
        self.level = cursor.read_u16::<LittleEndian>()?;

        // 读取分支
        let mut branches = Vec::with_capacity(self.child_cnt as usize);
        let mut offset = Self::HDR_SIZE;

        for _ in 0..self.child_cnt {
            if offset + Branch::BRANCH_SIZE > data.len() {
                return Err(UbiDumpError::ParseError(
                    format!("分支数据不足: 预期 {} 字节, 实际 {} 字节", Branch::BRANCH_SIZE, data.len() - offset)
                ));
            }

            let branch = Branch::parse(&data[offset..offset + Branch::BRANCH_SIZE])?;
            branches.push(branch);
            offset += Branch::BRANCH_SIZE;
        }

        self.branches = branches;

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

impl std::fmt::Display for UbiFsIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "INDEX: nchild={}, level={}", self.child_cnt, self.level)
    }
}
