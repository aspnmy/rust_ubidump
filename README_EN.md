# ubidump — UBIFS Image Parser & File Extractor

[中文](README.md)

`ubidump` is a Rust-based **UBI/UBIFS image parsing tool**. It extracts files, lists directory trees, dumps metadata and B-tree structures from UBI (Unsorted Block Image) flash images.

> Ported from [Willem Hengeveld](https://github.com/itsme)'s [Python ubidump](https://github.com/itsme/ubidump).

## Features

- **UBI image parsing** — Automatic PEB scanning, EC/VID header parsing, volume table mapping
- **UBIFS B-tree traversal** — Recursive index descent, leaf collection, key-based filtering
- **File extraction** — Single file to stdout, batch extraction to directory
- **Tree file listing** — Recursive directory tree output
- **B-tree dump** — Full index structure visualization
- **Node-level debugging** — Parse and print individual nodes by `LEB:OFF`
- **Raw hex dump** — Scan for all UBIFS/UBI magic bytes with location annotation
- **Volume operations** — Raw volume save, hex view
- **Compression support** — LZO / ZLIB / ZSTD decompression
- **CRC32-JAMCRC validation** — EC header, VID header, VTBL record, node data integrity
- **Multi-file batch processing** — Process multiple images at once

## Usage

```
ubidump [OPTIONS] <FILES>...
```

### File Extraction

```bash
# List files (tree format)
ubidump -l image.bin

# Extract single file to stdout
ubidump -c /etc/config/image.bin > config.txt

# Extract all files to directory
ubidump -s output_dir image.bin

# Extract multiple files
ubidump -c /etc/config -c /var/log/syslog image.bin
```

### Debug & Analysis

```bash
# Dump B-tree
ubidump -d image.bin

# Verbose + B-tree (with master node info)
ubidump -v -d image.bin

# Parse single node
ubidump --volume 0 --nodedump 0:0 image.bin

# Raw hex scan (search all nodes)
ubidump --rawdump image.bin

# Scan with offset and size limits
ubidump --rawdump --offset 0x100000 --length 0x1000 image.bin

# Hex view of volume region
ubidump --volume 0 --hexdump 0:0:256 image.bin

# Save raw volume data
ubidump --volume 0 --saveraw volume0.bin image.bin
```

### Raw UBIFS Image

```bash
# Process raw UBIFS images directly (no UBI layer)
ubidump -l ubifs.img
ubidump -s out_dir ubifs.img
```

### Custom Master Node Offset

```bash
# Manual override when auto-detection fails
ubidump -l -m 1:0x1000 image.bin
```

## CLI Options

| Option | Short | Description |
|--------|-------|-------------|
| `--savedir <DIR>` | `-s` | Extract all files to directory |
| `--cat <FILE>` | `-c` | Extract file to stdout (repeatable) |
| `--listfiles` | `-l` | Tree-format file listing |
| `--dumptree` | `-d` | Dump B-tree structure |
| `--rawdump` | | Raw hex scan for all nodes |
| `--hexdump <LEB:OFF:N>` | | Hex view of region |
| `--nodedump <LEB:OFF>` | | Parse and print single node |
| `--saveraw <FILE>` | | Save volume as raw data |
| `--volume <VOLNR>` | | Select volume ID |
| `--masteroffset <LNUM:OFFS>` | `-m` | Manual master node offset |
| `--root <ROOT>` | `-R` | Manual root node |
| `--encoding <ENC>` | `-e` | Filename encoding (default utf-8) |
| `--preserve` | `-p` | Preserve permissions and timestamps |
| `--verbose` | `-v` | Verbose output (cumulative) |
| `--debug` | | Abort on error |
| `--offset <OFFSET>` | | Scan start offset |
| `--length <LENGTH>` | | Scan length |
| `<FILES>` | | UBI/UBIFS image files to process |

## Supported Formats

| Format | Magic | Description |
|--------|-------|-------------|
| UBI image | `UBI#` (0x55424923) | Full UBI layer, automatic PEB/volume scan |
| Raw UBIFS | `0x06101831` | Direct UBIFS data image |

## Supported Compression

| Algorithm | Rust crate | Description |
|-----------|------------|-------------|
| LZO | `rust-lzo` | UBIFS default compression |
| ZLIB | `flate2` | Optional compression |
| ZSTD | `zstd` | Optional compression |

## Build

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Code quality
cargo clippy

# Output
target/release/ubidump
```

### Dependencies

- Rust edition 2024
- `clap` 4 — CLI argument parsing
- `crc` — CRC32-JAMCRC
- `rust-lzo` / `flate2` / `zstd` — Decompression
- `byteorder` — Big/little-endian I/O
- `chrono` — Timestamp handling
- `hex` — Hex encoding
- `anyhow` / `thiserror` — Error handling

## CI/CD

GitHub Actions automated cross-platform release builds.

Trigger a release:
```bash
git tag v0.1.0
git push origin v0.1.0
```

Build matrix (11 targets):

| Platform | Target Triple | Libc | CPU Arch | Use Case |
|----------|--------------|------|----------|----------|
| Linux | `x86_64-unknown-linux-gnu` | glibc | x86_64 (64-bit) | Desktop/Server |
| Linux | `x86_64-unknown-linux-musl` | musl | x86_64 (64-bit) | Alpine/Docker static |
| Linux | `i686-unknown-linux-musl` | musl | i686 (32-bit) | Legacy/Embedded |
| Linux | `aarch64-unknown-linux-gnu` | glibc | ARMv8 (64-bit) | Raspberry Pi/ARM server |
| Linux | `aarch64-unknown-linux-musl` | musl | ARMv8 (64-bit) | ARM Alpine/Docker |
| Linux | `armv7-unknown-linux-gnueabihf` | glibc | ARMv7 (32-bit) | Raspberry Pi 3- |
| Linux | `arm-unknown-linux-gnueabihf` | glibc | ARMv6 (32-bit) | Raspberry Pi Zero |
| macOS | `x86_64-apple-darwin` | — | Intel Mac | MacBook (Intel) |
| macOS | `aarch64-apple-darwin` | — | Apple Silicon | MacBook (M-series) |
| Windows | `x86_64-pc-windows-msvc` | MSVC | x86_64 (64-bit) | Windows 10/11 |
| Windows | `i686-pc-windows-msvc` | MSVC | i686 (32-bit) | Windows 32-bit |

> **glibc vs musl:** glibc builds offer better performance for desktop/server; musl builds are statically linked, ideal for Docker/Alpine. ARM targets cover the full Raspberry Pi range (Zero to 5).

## Linux Mount Reference

For verification against a real mount:

```bash
# Load NAND simulator (block size 0x40000)
modprobe nandsim first_id_byte=0x2c second_id_byte=0xac third_id_byte=0x90 fourth_id_byte=0x26
nandwrite /dev/mtd0 firmware-image.ubi
modprobe ubi mtd=/dev/mtd0,4096
mount -t ubifs -o ro /dev/ubi0_0 mnt
```

## Architecture

```
src/
├── main.rs                    CLI entry, command dispatch
├── error.rs                   Error types
├── ubifs/
│   ├── mod.rs                 Module exports
│   ├── common.rs              Constants & enums (magic, node types, key types)
│   ├── ec_header.rs           UBI erase count header (64B)
│   ├── vid_header.rs          UBI volume ID header (64B)
│   ├── vtbl_record.rs         UBI volume table record (200B)
│   ├── blocks.rs              UBI block scan, vmap, VTBL parsing
│   ├── volume.rs              Volume read interface (Volume trait)
│   ├── node.rs                UBIFS node header (24B) + UbiFsNode trait
│   ├── superblock.rs          UBIFS superblock node
│   ├── master.rs              UBIFS master node
│   ├── key.rs                 Key structure + name hash
│   ├── index.rs               B-tree index node + branches
│   ├── inode.rs               Inode node
│   ├── data.rs                Data node (LZO/ZLIB/ZSTD decompress)
│   ├── dir_entry.rs           Directory entry node
│   └── filesystem.rs          UBIFS filesystem (B-tree traversal, file find/export)
└── utils/
    ├── mod.rs
    ├── crc.rs                 CRC32-JAMCRC
    ├── hex_dump.rs            Hex dump formatter
    └── decompress.rs          Decompression wrappers
```

## Similar Tools

| Tool | Language | Description |
|------|----------|-------------|
| [ubi_reader](https://github.com/jrspruitt/ubi_reader/) | Python | Similar functionality, no file listing |
| [Original ubidump](https://github.com/itsme/ubidump) | Python | This project's predecessor |
| [ubi-utils/ubidump.c](http://lists.infradead.org/pipermail/linux-mtd/2014-July/054547.html) | C | Linux MTD toolchain ubidump |

## License

MIT
