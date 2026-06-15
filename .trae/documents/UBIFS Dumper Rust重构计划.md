# UBIFS Dumper Rust重构计划

## 1. 项目概述

UBIFS Dumper是一个用于查看和提取UBIFS（Unsorted Block Image）镜像内容的工具，支持多种操作模式，如列出文件、查看文件内容、转储B树结构等。

## 2. 项目结构设计

```
ubidump/
├── src/
│   ├── main.rs             # 主程序入口，命令行参数处理
│   ├── error.rs            # 错误处理模块
│   ├── ubifs/
│   │   ├── mod.rs          # UBIFS模块入口
│   │   ├── common.rs       # 通用结构和函数
│   │   ├── ec_header.rs    # 擦除计数头
│   │   ├── vid_header.rs   # 卷ID头
│   │   ├── vtbl_record.rs  # 卷表记录
│   │   ├── blocks.rs       # 块级访问
│   │   ├── volume.rs       # 卷级访问
│   │   ├── superblock.rs   # 超级块
│   │   ├── master.rs       # 主节点
│   │   ├── inode.rs        # inode节点
│   │   ├── data.rs         # 数据节点
│   │   ├── dir_entry.rs    # 目录项节点
│   │   ├── index.rs        # 索引节点
│   │   ├── key.rs          # 键值处理
│   │   ├── node.rs         # 通用节点处理
│   │   └── filesystem.rs   # 文件系统级访问
│   └── utils/
│       ├── mod.rs          # 工具模块入口
│       ├── crc.rs          # CRC校验
│       ├── decompress.rs   # 解压缩（LZO, ZLIB, ZSTD）
│       └── hex_dump.rs     # 十六进制转储
├── Cargo.toml              # 项目依赖和配置
├── README.md               # 项目说明文档
└── LICENSE                 # 许可证
```

## 3. 主要模块实现

### 3.1 核心功能模块

* **命令行参数处理**：使用`clap`库实现，支持所有原Python版本的命令行选项

* **UBIFS块级访问**：实现`UbiBlocks`类的功能，包括块扫描、卷表解析等

* **UBIFS卷级访问**：实现`UbiVolume`和`RawVolume`类的功能

* **UBIFS文件系统访问**：实现`UbiFs`类的功能，包括B树遍历、文件查找、文件内容提取等

* **节点解析**：实现各种UBIFS节点的解析，包括inode、数据、目录项、索引等

* **解压缩支持**：支持LZO、ZLIB和ZSTD压缩算法

### 3.2 依赖管理

| 依赖库         | 用途      |
| ----------- | ------- |
| `clap`      | 命令行参数处理 |
| `crc`       | CRC校验   |
| `lzo`       | LZO解压缩  |
| `flate2`    | ZLIB解压缩 |
| `zstd`      | ZSTD解压缩 |
| `anyhow`    | 错误处理    |
| `thiserror` | 自定义错误类型 |

## 4. 实现步骤

### 4.1 阶段一：基础结构搭建

1. 创建项目骨架和目录结构
2. 配置Cargo.toml，添加必要依赖
3. 实现错误处理模块
4. 实现工具模块（CRC校验、解压缩等）

### 4.2 阶段二：UBIFS块级和卷级实现

1. 实现核心数据结构和枚举类型
2. 实现擦除计数头（`UbiEcHeader`）
3. 实现卷ID头（`UbiVidHead`）
4. 实现卷表记录（`UbiVtblRecord`）
5. 实现块级访问（`UbiBlocks`）
6. 实现卷级访问（`UbiVolume`, `RawVolume`）

### 4.3 阶段三：UBIFS文件系统实现

1. 实现键值处理（`unpackkey`, `packkey`等）
2. 实现通用节点头（`UbiFsCommonHeader`）
3. 实现各种节点类型：

   * 超级块（`UbiFsSuperblock`）

   * 主节点（`UbiFsMaster`）

   * inode节点（`UbiFsInode`）

   * 数据节点（`UbiFsData`）

   * 目录项节点（`UbiFsDirEntry`）

   * 索引节点（`UbiFsIndex`）
4. 实现文件系统访问（`UbiFs`）

### 4.4 阶段四：主程序和命令行实现

1. 实现命令行参数解析
2. 实现主程序逻辑
3. 实现各种命令处理：

   * 列出文件（`-l`）

   * 查看文件内容（`-c`）

   * 转储B树结构（`-d`）

   * 十六进制转储（`--hexdump`）

   * 保存原始卷（`--saveraw`）

   * 原始转储（`--rawdump`）

### 4.5 阶段五：测试和优化

1. 实现单元测试
2. 实现集成测试
3. 优化性能
4. 修复所有警告
5. 完善文档

## 5. 代码风格和规范

* 遵循Rust官方风格指南（`rustfmt`）

* 使用`clippy`进行代码质量检查

* 所有函数和结构体都添加详细的中文注释

* 使用适当的错误处理（`Result`类型，`anyhow`库）

* 避免使用不安全代码（`unsafe`）

* 优化内存使用和性能

## 6. 测试计划

* 使用原Python版本的测试用例进行测试

* 测试各种UBIFS镜像格式

* 测试所有命令行选项

* 测试不同的压缩算法

* 测试边缘情况和错误处理

## 7. 预期成果

* 功能完整的Rust版本UBIFS Dumper

* 与原Python版本兼容的命令行接口

* 更好的性能和内存使用

* 更可靠的错误处理

* 完善的文档和测试

## 8. 后续优化方向

* 支持更多UBIFS特性（如扩展属性）

* 实现更高效的B树遍历算法

* 添加并行处理支持

* 支持更多压缩算法

* 实现GUI界面（可选）

通过以上计划，我们将使用Rust语言重构UBIFS Dumper项目，保持原有功能的同时，提高性能和可靠性。
