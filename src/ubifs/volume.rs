use crate::error::{UbiDumpError, Result};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Seek, SeekFrom, Read, Write};

/// UBI 卷接口
pub trait Volume {
    /// 读取卷数据
    fn read(&mut self, lnum: u32, offs: usize, size: usize) -> Result<Vec<u8>>;
}

/// UBI 卷实现（从 UBI 镜像的某个卷提取）
pub struct UbiVolume {
    file: File,
    leb_size: usize,
    /// 数据偏移量（跳过 EC 头 + VID 头）
    data_ofs: usize,
    vol_id: u32,
    /// 逻辑块号 -> 物理块号映射（仅本卷）
    l2p: HashMap<u32, u32>,
}

impl UbiVolume {
    pub fn new(file: File, leb_size: usize, data_ofs: usize, vol_id: u32, l2p: HashMap<u32, u32>) -> Self {
        Self { file, leb_size, data_ofs, vol_id, l2p }
    }

    /// 保存原始卷数据到文件
    pub fn save_raw(&mut self, filename: &str) -> Result<()> {
        let mut output = File::create(filename)?;
        let nleb = self.l2p.len() as u32;
        for lnum in 0..nleb {
            let data = self.read(lnum, 0, self.leb_size - self.data_ofs)?;
            output.write_all(&data)?;
        }
        Ok(())
    }

    /// 十六进制转储
    pub fn hexdump(&mut self, lnum: u32, offs: usize, size: usize) -> Result<()> {
        let data = self.read(lnum, offs, size)?;
        let hex_str = crate::utils::hex_dump::hex_dump(&data, 0, 16, true);
        println!("{}", hex_str);
        Ok(())
    }
}

impl Volume for UbiVolume {
    fn read(&mut self, lnum: u32, offs: usize, size: usize) -> Result<Vec<u8>> {
        let phys = self.l2p.get(&lnum).ok_or(UbiDumpError::VolumeNotFound(self.vol_id))?;
        let file_offset = (*phys as u64) * self.leb_size as u64 + self.data_ofs as u64 + offs as u64;
        self.file.seek(SeekFrom::Start(file_offset))?;
        let mut data = vec![0u8; size];
        self.file.read_exact(&mut data)?;
        Ok(data)
    }
}

/// 原始卷实现（直接访问原始 UBIFS 镜像文件）
pub struct RawVolume {
    file: File,
    pub leb_size: usize,
}

impl RawVolume {
    pub fn new(filename: &str) -> Result<Self> {
        let mut file = File::open(filename)?;
        let leb_size = Self::find_block_size(&mut file)?;
        Ok(Self { file, leb_size })
    }

    fn find_block_size(file: &mut File) -> Result<usize> {
        file.seek(SeekFrom::Start(0))?;
        let mut data = vec![0u8; 0x200];
        file.read_exact(&mut data)?;

        let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
        if magic == 0x06101831 {
            let node_type = data[14];
            if node_type == 6 {
                let leb_size = u32::from_le_bytes(data[36..40].try_into().unwrap());
                return Ok(leb_size as usize);
            }
        }
        Ok(0x20000)
    }
}

impl Volume for RawVolume {
    fn read(&mut self, lnum: u32, offs: usize, size: usize) -> Result<Vec<u8>> {
        let file_offset = (lnum as u64) * self.leb_size as u64 + offs as u64;
        self.file.seek(SeekFrom::Start(file_offset))?;
        let mut data = vec![0u8; size];
        self.file.read_exact(&mut data)?;
        Ok(data)
    }
}
