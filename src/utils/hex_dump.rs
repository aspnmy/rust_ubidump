use std::fmt::Write;

/// 将二进制数据转换为十六进制转储格式
///
/// # 参数
/// * `data` - 要转储的二进制数据
/// * `offset` - 起始偏移量
/// * `bytes_per_line` - 每行显示的字节数
/// * `show_ascii` - 是否显示ASCII字符
///
/// # 返回值
/// 十六进制转储格式的字符串
pub fn hex_dump(data: &[u8], offset: usize, bytes_per_line: usize, show_ascii: bool) -> String {
    let mut result = String::new();
    let mut ascii_buffer = String::new();
    
    for (i, byte) in data.iter().enumerate() {
        // 每bytes_per_line字节开始新行
        if i % bytes_per_line == 0 {
            // 不是第一行，先输出上一行的ASCII部分
            if i != 0 {
                if show_ascii {
                    write!(result, " | {}", ascii_buffer).unwrap();
                }
                writeln!(result).unwrap();
                ascii_buffer.clear();
            }
            // 输出偏移量
            write!(result, "{:08x}: ", offset + i).unwrap();
        }
        
        // 输出十六进制字节
        write!(result, "{:02x} ", byte).unwrap();
        
        // 构建ASCII部分
        if show_ascii {
            if *byte >= 0x20 && *byte <= 0x7e {
                ascii_buffer.push(*byte as char);
            } else {
                ascii_buffer.push('.');
            }
        }
    }
    
    // 输出最后一行的ASCII部分
    if show_ascii && !ascii_buffer.is_empty() {
        // 补齐空格
        let padding = (bytes_per_line - (data.len() % bytes_per_line)) % bytes_per_line;
        for _ in 0..padding {
            write!(result, "   ").unwrap();
        }
        write!(result, " | {}", ascii_buffer).unwrap();
    }
    
    result
}
