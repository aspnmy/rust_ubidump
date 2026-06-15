use crate::error::{UbiDumpError, Result};
use rust_lzo;

/// 压缩类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionType {
    /// 无压缩
    None = 0,
    /// LZO压缩
    Lzo = 1,
    /// ZLIB压缩
    Zlib = 2,
    /// ZSTD压缩
    Zstd = 3,
}

impl CompressionType {
    /// 从数值创建压缩类型
    ///
    /// # 参数
    /// * `value` - 压缩类型的数值表示
    ///
    /// # 返回值
    /// 对应的压缩类型，如果数值无效则返回None
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Lzo),
            2 => Some(Self::Zlib),
            3 => Some(Self::Zstd),
            _ => None,
        }
    }
}

/// 解压缩数据
///
/// # 参数
/// * `data` - 压缩后的数据
/// * `expected_size` - 预期解压缩后的数据大小
/// * `compression_type` - 压缩类型
///
/// # 返回值
/// 解压缩后的数据
pub fn decompress(data: &[u8], expected_size: usize, compression_type: CompressionType) -> Result<Vec<u8>> {
    match compression_type {
        CompressionType::None => {
            // 无压缩，直接返回数据
            Ok(data.to_vec())
        },
        CompressionType::Lzo => {
            // LZO解压缩
            let mut output = vec![0u8; expected_size];
            let (result_slice, err) = rust_lzo::LZOContext::decompress_to_slice(data, &mut output);
            match err {
                rust_lzo::LZOError::OK => {
                    if result_slice.len() != expected_size {
                        Err(UbiDumpError::CompressError(format!(
                            "LZO解压缩大小不匹配: 预期 {} 字节, 实际 {} 字节", 
                            expected_size, result_slice.len()
                        )))
                    } else {
                        Ok(output)
                    }
                },
                _ => {
                    Err(UbiDumpError::CompressError("LZO解压缩失败".to_string()))
                }
            }
        },
        CompressionType::Zlib => {
            // ZLIB解压缩
            let mut decoder = flate2::read::ZlibDecoder::new(data);
            let mut output = Vec::with_capacity(expected_size);
            match std::io::copy(&mut decoder, &mut output) {
                Ok(size) => {
                    if size as usize != expected_size {
                        Err(UbiDumpError::CompressError(format!(
                            "ZLIB解压缩大小不匹配: 预期 {} 字节, 实际 {} 字节", 
                            expected_size, size
                        )))
                    } else {
                        Ok(output)
                    }
                },
                Err(e) => {
                    Err(UbiDumpError::CompressError(format!("ZLIB解压缩失败: {:?}", e)))
                }
            }
        },
        CompressionType::Zstd => {
            // ZSTD解压缩
            let mut output = vec![0u8; expected_size];
            match zstd::bulk::decompress_to_buffer(data, &mut output) {
                Ok(size) => {
                    if size != expected_size {
                        Err(UbiDumpError::CompressError(format!(
                            "ZSTD解压缩大小不匹配: 预期 {} 字节, 实际 {} 字节", 
                            expected_size, size
                        )))
                    } else {
                        Ok(output)
                    }
                },
                Err(e) => {
                    Err(UbiDumpError::CompressError(format!("ZSTD解压缩失败: {:?}", e)))
                }
            }
        },
    }
}
