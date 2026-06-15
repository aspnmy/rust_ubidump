use crate::ubifs::common::KeyType;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
/// UBIFS 键结构
pub struct Key {
    /// inode号
    pub inum: u32,
    /// 键类型
    pub ityp: KeyType,
    /// 值
    pub value: u32,
}

impl Key {
    /// 创建新的键
    ///
    /// # 参数
    /// * `inum` - inode号
    /// * `ityp` - 键类型
    /// * `value` - 值
    ///
    /// # 返回值
    /// 新创建的键
    pub fn new(inum: u32, ityp: KeyType, value: u32) -> Self {
        Self {
            inum,
            ityp,
            value,
        }
    }
    
    /// 从二进制数据解析键
    ///
    /// # 参数
    /// * `data` - 要解析的二进制数据
    ///
    /// # 返回值
    /// 解析后的键
    pub fn unpack(data: &[u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }
        
        let inum = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let value = u32::from_le_bytes(data[4..8].try_into().unwrap());
        
        let ityp = (value >> 29) as u8;
        let ityp = KeyType::from_u8(ityp)?;
        
        let value = value & 0x1FFFFFFF;
        
        Some(Self {
            inum,
            ityp,
            value,
        })
    }
    
    /// 格式化键为字符串
    ///
    /// # 返回值
    /// 格式化后的字符串
    pub fn format(&self) -> String {
        format!("{:05}:{:?}:{:08x}", self.inum, self.ityp, self.value)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format())
    }
}

/// 计算名称哈希值
///
/// # 参数
/// * `name` - 文件名
///
/// # 返回值
/// 哈希值
pub fn name_hash(name: &[u8]) -> u32 {
    let mut a = 0u32;
    for &b in name {
        a += (b as u32) << 4;
        a += (b as u32) >> 4;
        a &= 0xFFFFFFFF;
        a *= 11;
        a &= 0xFFFFFFFF;
    }
    a &= 0x1FFFFFFF;
    if a <= 2 {
        a += 3;
    }
    a
}
