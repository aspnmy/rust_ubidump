# ubidump — UBIFS 镜像解析与文件提取工具

[English](README_EN.md)

`ubidump` 是一个用 Rust 编写的 **UBI/UBIFS 镜像解析工具**，支持从 UBI (Unsorted Block Image) 格式的 Flash 镜像中解析 UBIFS 文件系统，提取文件、列出目录结构、转储元数据和 B 树结构。

> 基于 [Willem Hengeveld](https://github.com/itsme) 的 [Python 版 ubidump](https://github.com/itsme/ubidump) 移植重构。

## 功能

- **UBI 镜像解析** — 自动扫描 PEB，解析 EC 头/VID 头，构建卷映射表
- **UBIFS B 树遍历** — 递归下降索引节点，收集叶子分支，按 key 过滤
- **文件提取** — 支持单文件提取到 stdout 和批量提取到目录
- **树形文件列表** — 递归列出目录结构（树形输出）
- **B 树转储** — 打印完整的 B 树索引结构（可视化层级）
- **节点级调试** — 按 `LEB:OFF` 解析并打印单个节点
- **原始十六进制转储** — 搜索所有 UBIFS/UBI 魔术字，标注节点位置
- **卷级操作** — 卷数据裸保存、十六进制查看
- **压缩支持** — LZO / ZLIB / ZSTD 三种解压缩
- **CRC32-JAMCRC 校验** — 验证 EC 头、VID 头、VTBL 记录、节点数据完整性
- **多文件批量处理** — 同时处理多个镜像文件

## 架构

```
UBI 镜像 (.bin/.img)
    │
    ├── UBI 格式 (魔数 "UBI#")
    │   └── UbiBlocks  — 块级扫描，构建 vmap
    │       └── UbiVolume  — 按卷读取数据
    │
    └── 裸 UBIFS 格式 (魔数 0x06101831)
        └── RawVolume  — 直接读取
                    │
                    └── UbiFs  — UBIFS 文件系统
                        ├── 加载超级块 (LEB 0)
                        ├── 加载主节点 (LEB 1)
                        ├── 加载根索引节点
                        └── B 树遍历 → 文件提取
```

### 模块结构

```
src/
├── main.rs                    CLI 入口，命令分发
├── error.rs                   错误类型定义
├── ubifs/
│   ├── mod.rs                 模块导出
│   ├── common.rs              常量和枚举（魔术字、节点类型、键类型）
│   ├── ec_header.rs           解析 UBI 擦除计数头 (64B)
│   ├── vid_header.rs          解析 UBI 卷 ID 头 (64B)
│   ├── vtbl_record.rs         解析 UBI 卷表记录 (200B)
│   ├── blocks.rs              UBI 块级扫描，vmap 构建，VTBL 解析
│   ├── volume.rs              卷读取接口 (Volume trait + UbiVolume + RawVolume)
│   ├── node.rs                UBIFS 节点公共头 (24B) + 节点接口 (UbiFsNode trait)
│   ├── superblock.rs          UBIFS 超级块节点
│   ├── master.rs              UBIFS 主节点
│   ├── key.rs                 键结构 + 名称哈希
│   ├── index.rs               B 树索引节点 + 分支
│   ├── inode.rs               inode 节点
│   ├── data.rs                数据节点（含 LZO/ZLIB/ZSTD 解压）
│   ├── dir_entry.rs           目录项节点
│   └── filesystem.rs          UBIFS 文件系统（B 树遍历、文件查找/导出）
└── utils/
    ├── mod.rs
    ├── crc.rs                  CRC32-JAMCRC 校验
    ├── hex_dump.rs             十六进制转储格式化
    └── decompress.rs           解压缩封装
```

## 使用

```
ubidump [选项] <文件...>
```

### 文件提取

```bash
# 列出文件（树形结构）
ubidump -l image.bin

# 提取单个文件到 stdout
ubidump -c /etc/config/image.bin > config.txt

# 提取所有文件到目录
ubidump -s output_dir image.bin

# 提取多个文件
ubidump -c /etc/config -c /var/log/syslog image.bin
```

### 调试分析

```bash
# 转储 B 树
ubidump -d image.bin

# 详细模式 + B 树（含主节点信息）
ubidump -v -d image.bin

# 解析单个节点
ubidump --volume 0 --nodedump 0:0 image.bin

# 原始十六进制扫描（搜索所有节点）
ubidump --rawdump image.bin

# 指定扫描偏移和大小
ubidump --rawdump --offset 0x100000 --length 0x1000 image.bin

# 十六进制查看卷指定区域
ubidump --volume 0 --hexdump 0:0:256 image.bin

# 保存整个卷为裸数据
ubidump --volume 0 --saveraw volume0.bin image.bin
```

### 裸 UBIFS 镜像

```bash
# 直接处理裸 UBIFS 镜像（无 UBI 层）
ubidump -l ubifs.img
ubidump -s out_dir ubifs.img
```

### 指定主节点偏移

```bash
# 当自动查找主节点失败时手动指定
ubidump -l -m 1:0x1000 image.bin
```

### 调试模式

```bash
# 遇到错误立即中止
ubidump --debug image.bin

# 同时处理多个文件
ubidump -l image1.bin image2.bin
```

### 查看卷信息

```bash
# 查看所有卷
ubidump -v image.bin

# 查看并转储 B 树
ubidump -vv -d image.bin
```

## CLI 参数

| 参数 | 缩写 | 说明 |
|------|------|------|
| `--savedir <DIR>` | `-s` | 提取所有文件到指定目录 |
| `--cat <FILE>` | `-c` | 提取单个文件到 stdout（可重复） |
| `--listfiles` | `-l` | 树形列出文件 |
| `--dumptree` | `-d` | 转储 B 树结构 |
| `--rawdump` | | 原始十六进制扫描所有节点 |
| `--hexdump <LEB:OFF:N>` | | 十六进制查看指定区域 |
| `--nodedump <LEB:OFF>` | | 解析并打印单个节点 |
| `--saveraw <FILE>` | | 将卷保存为裸数据文件 |
| `--volume <VOLNR>` | | 指定卷 ID |
| `--masteroffset <LNUM:OFFS>` | `-m` | 手动指定主节点位置 |
| `--root <ROOT>` | `-R` | 手动指定根节点 |
| `--encoding <ENC>` | `-e` | 文件名编码（默认 utf-8） |
| `--preserve` | `-p` | 保留权限和时间戳 |
| `--verbose` | `-v` | 详细输出（可累加） |
| `--debug` | | 遇到错误中止 |
| `--offset <OFFSET>` | | 扫描起始偏移 |
| `--length <LENGTH>` | | 扫描大小 |
| `<FILES>` | | 要处理的 UBI/UBIFS 镜像文件 |

## 支持的文件格式

| 格式 | 魔数 | 说明 |
|------|------|------|
| UBI 镜像 | `UBI#` (0x55424923) | 含 UBI 层的完整镜像，自动扫描 PEB 和卷表 |
| 裸 UBIFS | `0x06101831` | 直接包含 UBIFS 数据的镜像文件 |

## 支持的压缩算法

| 算法 | Rust crate | 说明 |
|------|------------|------|
| LZO | `rust-lzo` | UBIFS 默认压缩格式 |
| ZLIB | `flate2` | 可选压缩格式 |
| ZSTD | `zstd` | 可选压缩格式 |

## Linux 挂载参考

如需在 Linux 上挂载 UBI 镜像进行对比验证：

```bash
# 加载 NAND 模拟器（块大小 0x40000）
modprobe nandsim first_id_byte=0x2c second_id_byte=0xac third_id_byte=0x90 fourth_id_byte=0x26
nandwrite /dev/mtd0 firmware-image.ubi
modprobe ubi mtd=/dev/mtd0,4096
mount -t ubifs -o ro /dev/ubi0_0 mnt
```

## 构建

```bash
# 调试构建
cargo build

# 发布构建
cargo build --release

# 代码质量检查
cargo clippy

# 产物
target/release/ubidump.exe
```

### 依赖

- Rust edition 2024
- `clap` 4 — CLI 参数解析
- `crc` — CRC32-JAMCRC
- `rust-lzo` / `flate2` / `zstd` — 解压缩
- `byteorder` — 大/小端数据读取
- `chrono` — 时间戳处理
- `hex` — 十六进制编码
- `anyhow` / `thiserror` — 错误处理

## CI/CD 自动发布

项目使用 GitHub Actions 实现跨平台自动发布。

触发发布：
```bash
git tag v0.1.0
git push origin v0.1.0
```

构建矩阵（11 个目标平台）：

| 平台 | 目标三元组 | 运行时库 | CPU 架构 | 适用场景 |
|------|-----------|---------|---------|---------|
| Linux | `x86_64-unknown-linux-gnu` | glibc | x86_64 (64位) | 桌面/服务器主流 |
| Linux | `x86_64-unknown-linux-musl` | musl | x86_64 (64位) | Alpine/Docker 静态编译 |
| Linux | `i686-unknown-linux-musl` | musl | i686 (32位) | 旧硬件/嵌入式 |
| Linux | `aarch64-unknown-linux-gnu` | glibc | ARMv8 (64位) | 树莓派/ARM服务器 |
| Linux | `aarch64-unknown-linux-musl` | musl | ARMv8 (64位) | ARM Alpine/Docker |
| Linux | `armv7-unknown-linux-gnueabihf` | glibc | ARMv7 (32位) | 树莓派3及以下 |
| Linux | `arm-unknown-linux-gnueabihf` | glibc | ARMv6 (32位) | 树莓派Zero/旧ARM |
| macOS | `x86_64-apple-darwin` | — | Intel Mac | MacBook Pro/Air (Intel) |
| macOS | `aarch64-apple-darwin` | — | Apple Silicon | MacBook Pro/Air (M芯片) |
| Windows | `x86_64-pc-windows-msvc` | MSVC | x86_64 (64位) | Win10/11 主流 |
| Windows | `i686-pc-windows-msvc` | MSVC | i686 (32位) | Win10/11 32位兼容 |

> **glibc vs musl 说明：** glibc 版本性能更优，适合桌面/服务器环境；musl 版本静态链接，不依赖系统运行时，适合 Docker/Alpine 容器。ARM 版本覆盖树莓派全系列（Zero 到 5）。

## 文件格式参考

| 结构 | 大小 | 内容 |
|------|------|------|
| EC 头 | 64B | 魔数 `UBI#`、擦除计数、VID 头偏移、数据偏移、镜像序列、CRC |
| VID 头 | 64B | 魔数 `UBI!`、卷 ID、逻辑块号、数据大小/CRC、序列号 |
| VTBL 记录 | 200B | 保留 PEB、对齐、数据填充、卷类型、卷名、CRC |
| UBIFS 节点头 | 24B | 魔数 `0x06101831`、CRC、序列号、长度、节点类型 |
| inode 节点 | 变长 | 文件元数据（大小、权限、时间戳、链接数等） |
| data 节点 | 变长 | 文件数据块（可能经 LZO/ZLIB/ZSTD 压缩） |
| dir_entry 节点 | 变长 | 目录项（文件名 + inode 号 + 类型） |
| 索引节点 | 变长 | B 树分支 (key + lnum + offs)，多级索引 |

### B 树 key 结构

key = `inum` (32bit) + `type|value` (32bit，高3位为类型，低29位为值)

| 类型 | 值含义 |
|------|--------|
| Inode (0) | 0 |
| Data (1) | 文件块号 |
| DirEntry (2) | 名称哈希值 |
| Xattr (3) | 扩展属性键哈希 |

## 类似工具

| 工具 | 语言 | 说明 |
|------|------|------|
| [ubi_reader](https://github.com/jrspruitt/ubi_reader/) | Python | 功能类似，不支持文件列表 |
| [原始 ubidump](https://github.com/itsme/ubidump) | Python | 本项目的原始版本 |
| [ubi-utils/ubidump.c](http://lists.infradead.org/pipermail/linux-mtd/2014-July/054547.html) | C | Linux MTD 工具链中的 ubidump |

## 许可证

MIT
