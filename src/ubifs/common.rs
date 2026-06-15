/// UBI 擦除计数头魔术数字
pub const UBI_EC_MAGIC: &[u8; 4] = b"UBI#";

/// UBI 卷ID头魔术数字
pub const UBI_VID_MAGIC: &[u8; 4] = b"UBI!";

/// UBIFS 节点魔术数字
pub const UBIFS_NODE_MAGIC: u32 = 0x06101831;

/// VTBL卷ID
pub const VTBL_VOLID: u32 = 0x7fffefff;

/// UBIFS 根 inode 号
pub const UBIFS_ROOT_INUM: u32 = 1;

/// 键类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeyType {
    /// Inode键
    Inode = 0,
    /// 数据键
    Data = 1,
    /// 目录项键
    DirEntry = 2,
    /// 扩展属性键
    Xattr = 3,
}

impl KeyType {
    /// 从数值创建键类型
    ///
    /// # 参数
    /// * `value` - 键类型的数值表示
    ///
    /// # 返回值
    /// 对应的键类型，如果数值无效则返回None
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Inode),
            1 => Some(Self::Data),
            2 => Some(Self::DirEntry),
            3 => Some(Self::Xattr),
            _ => None,
        }
    }
}

/// 节点类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    /// Inode节点
    Inode = 0,
    /// 数据节点
    Data = 1,
    /// 目录项节点
    DirEntry = 2,
    /// 扩展属性节点
    Xattr = 3,
    /// 截断节点
    Truncation = 4,
    /// 填充节点
    Padding = 5,
    /// 超级块节点
    Superblock = 6,
    /// 主节点
    Master = 7,
    /// LEB引用节点
    LebRef = 8,
    /// 索引节点
    Index = 9,
    /// 提交开始节点
    CommitStart = 10,
    /// 孤儿节点
    Orphan = 11,
}

impl NodeType {
    /// 从数值创建节点类型
    ///
    /// # 参数
    /// * `value` - 节点类型的数值表示
    ///
    /// # 返回值
    /// 对应的节点类型，如果数值无效则返回None
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Inode),
            1 => Some(Self::Data),
            2 => Some(Self::DirEntry),
            3 => Some(Self::Xattr),
            4 => Some(Self::Truncation),
            5 => Some(Self::Padding),
            6 => Some(Self::Superblock),
            7 => Some(Self::Master),
            8 => Some(Self::LebRef),
            9 => Some(Self::Index),
            10 => Some(Self::CommitStart),
            11 => Some(Self::Orphan),
            _ => None,
        }
    }
}

/// Inode类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InodeType {
    /// FIFO
    Fifo = 1,
    /// 字符设备
    CharDev = 2,
    /// 目录
    Directory = 4,
    /// 块设备
    BlockDev = 6,
    /// 普通文件
    Regular = 8,
    /// 符号链接
    Symlink = 10,
    /// 套接字
    Socket = 12,
}

impl InodeType {
    /// 从数值创建inode类型
    ///
    /// # 参数
    /// * `value` - inode类型的数值表示
    ///
    /// # 返回值
    /// 对应的inode类型，如果数值无效则返回None
    pub fn from_u16(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::Fifo),
            2 => Some(Self::CharDev),
            4 => Some(Self::Directory),
            6 => Some(Self::BlockDev),
            8 => Some(Self::Regular),
            10 => Some(Self::Symlink),
            12 => Some(Self::Socket),
            _ => None,
        }
    }
    
    /// 从模式创建inode类型
    ///
    /// # 参数
    /// * `mode` - inode模式
    ///
    /// # 返回值
    /// 对应的inode类型
    pub fn from_mode(mode: u32) -> Option<Self> {
        let type_bits = (mode >> 12) & 0xF;
        Self::from_u16(type_bits as u16)
    }
}

