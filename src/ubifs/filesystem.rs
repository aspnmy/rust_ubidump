use crate::error::{UbiDumpError, Result};
use crate::ubifs::{
    common::{NodeType, KeyType, UBIFS_ROOT_INUM},
    node::UbiFsCommonHeader, node::UbiFsNode,
    superblock::UbiFsSuperblock, master::UbiFsMaster,
    inode::UbiFsInode, data::UbiFsData, dir_entry::UbiFsDirEntry,
    index::{UbiFsIndex, Branch}, key::Key, key::name_hash,
    volume::Volume,
};
use std::io::Write;

/// UBIFS 文件系统
pub struct UbiFs {
    vol: Box<dyn Volume>,
    pub sb: Option<UbiFsSuperblock>,
    pub mst: Option<UbiFsMaster>,
    pub root: Option<UbiFsIndex>,
}

impl UbiFs {
    /// 创建 UBIFS 实例，加载超级块、主节点和根索引
    pub fn new(vol: Box<dyn Volume>, master_offset: Option<(u32, u32)>) -> Result<Self> {
        let mut fs = Self { vol, sb: None, mst: None, root: None };
        fs.load_superblock()?;
        fs.load_master(master_offset)?;
        fs.load_root()?;
        Ok(fs)
    }

    // ── 加载阶段 ──────────────────────────────────────────

    fn load_superblock(&mut self) -> Result<()> {
        let node = self.read_node(0, 0)?;
        if node.get_node_type() != NodeType::Superblock {
            return Err(UbiDumpError::ParseError("无效的超级块节点类型".to_string()));
        }
        let sb = node.as_any().downcast_ref::<UbiFsSuperblock>()
            .ok_or(UbiDumpError::ParseError("节点类型错误: 预期超级块".to_string()))?;
        self.sb = Some(sb.clone());
        Ok(())
    }

    fn load_master(&mut self, master_offset: Option<(u32, u32)>) -> Result<()> {
        let mst = match master_offset {
            Some((lnum, offs)) => {
                let node = self.read_node(lnum, offs)?;
                if node.get_node_type() != NodeType::Master {
                    return Err(UbiDumpError::ParseError("无效的主节点类型".to_string()));
                }
                node.as_any().downcast_ref::<UbiFsMaster>()
                    .ok_or(UbiDumpError::ParseError("节点类型错误: 预期主节点".to_string()))?
                    .clone()
            }
            None => *self.find_most_recent_master()?,
        };
        self.mst = Some(mst);
        Ok(())
    }

    fn load_root(&mut self) -> Result<()> {
        let mst = self.mst.as_ref().ok_or(UbiDumpError::ParseError("主节点未加载".to_string()))?;
        let node = self.read_node(mst.root_lnum, mst.root_offs)?;
        if node.get_node_type() != NodeType::Index {
            return Err(UbiDumpError::ParseError("无效的根节点类型".to_string()));
        }
        let root = node.as_any().downcast_ref::<UbiFsIndex>()
            .ok_or(UbiDumpError::ParseError("节点类型错误: 预期根索引节点".to_string()))?;
        self.root = Some(root.clone());
        Ok(())
    }

    fn find_most_recent_master(&mut self) -> Result<Box<UbiFsMaster>> {
        let mut o = 0;
        let mut most_recent: Option<Box<UbiFsMaster>> = None;
        while o < 0x10000 {
            match self.read_node(1, o) {
                Ok(node) if node.get_node_type() == NodeType::Master => {
                    let mst = node.as_any().downcast_ref::<UbiFsMaster>()
                        .ok_or(UbiDumpError::ParseError("节点类型错误: 预期主节点".to_string()))?;
                    if most_recent.is_none() || mst.cmt_no > most_recent.as_ref().unwrap().cmt_no {
                        most_recent = Some(Box::new(mst.clone()));
                    }
                }
                Err(_) => break,
                _ => {}
            }
            o += 0x1000;
        }
        most_recent.ok_or(UbiDumpError::ParseError("未找到主节点".to_string()))
    }

    // ── 节点读写 ──────────────────────────────────────────

    /// 从指定位置读取并解析一个 UBIFS 节点
    pub fn read_node(&mut self, lnum: u32, offs: u32) -> Result<Box<dyn UbiFsNode>> {
        let hdr_data = self.vol.read(lnum, offs as usize, UbiFsCommonHeader::HDR_SIZE)?;
        let mut hdr = UbiFsCommonHeader::parse(&hdr_data)?;
        hdr.lnum = lnum;
        hdr.offs = offs;

        let node_data = self.vol.read(lnum, offs as usize, hdr.len as usize)?;
        hdr.verify_crc(&node_data)?;

        let mut node = hdr.get_node()?;
        node.parse(&node_data[UbiFsCommonHeader::HDR_SIZE..])?;
        node.set_header(hdr);
        Ok(node)
    }

    /// 转储单个节点信息
    pub fn dump_node(&mut self, lnum: u32, offs: u32) -> Result<()> {
        let node = self.read_node(lnum, offs)?;
        let hdr = node.get_header().unwrap();
        println!("[{:03}:0x{:05x}-0x{:05x}] {}",
                 lnum, offs, offs + hdr.len, node);
        Ok(())
    }

    // ── B树遍历核心 ──────────────────────────────────────

    /// 收集指定索引节点下所有叶子分支（level==0 的分支）
    fn collect_leaf_branches(&mut self, idx: &UbiFsIndex) -> Result<Vec<Branch>> {
        let mut out = Vec::new();
        if idx.level == 0 {
            // 已经是叶子层，直接返回所有分支
            out.extend(idx.branches.iter().cloned());
        } else {
            for b in &idx.branches {
                let child = self.read_node(b.lnum, b.offs)?;
                if child.get_node_type() != NodeType::Index {
                    continue;
                }
                let child_idx = child.as_any().downcast_ref::<UbiFsIndex>()
                    .ok_or(UbiDumpError::ParseError("节点类型错误: 预期索引节点".to_string()))?;
                out.extend(self.collect_leaf_branches(child_idx)?);
            }
        }
        Ok(out)
    }

    /// 遍历 B 树，收集所有叶子层分支（按 key 排序）
    fn all_leaf_branches(&mut self) -> Result<Vec<Branch>> {
        let root = self.root.clone()
            .ok_or(UbiDumpError::ParseError("根节点未加载".to_string()))?;
        self.collect_leaf_branches(&root)
    }

    /// 读取叶子节点并按其 key 过滤（仅返回 key.inum == inum 且 key.ityp == ityp 的节点）
    fn read_leaf_nodes_by_key<F>(&mut self, predicate: F) -> Result<Vec<Box<dyn UbiFsNode>>>
    where
        F: Fn(&Key) -> bool,
    {
        let branches = self.all_leaf_branches()?;
        let mut nodes = Vec::new();
        for b in &branches {
            let node = self.read_node(b.lnum, b.offs)?;
            let node_key = match node.get_node_type() {
                NodeType::Inode => {
                    let ino = node.as_any().downcast_ref::<UbiFsInode>()
                        .ok_or(UbiDumpError::ParseError("类型错误".to_string()))?;
                    Some(ino.key)
                }
                NodeType::Data => {
                    let d = node.as_any().downcast_ref::<UbiFsData>()
                        .ok_or(UbiDumpError::ParseError("类型错误".to_string()))?;
                    Some(d.key)
                }
                NodeType::DirEntry => {
                    let de = node.as_any().downcast_ref::<UbiFsDirEntry>()
                        .ok_or(UbiDumpError::ParseError("类型错误".to_string()))?;
                    Some(de.key)
                }
                _ => None,
            };
            if let Some(k) = node_key
                && predicate(&k)
            {
                nodes.push(node);
            }
        }
        Ok(nodes)
    }

    // ── 列出文件 ──────────────────────────────────────────

    /// 递归列出文件（以树形输出）
    pub fn list_files(&mut self) -> Result<()> {
        let entries = self.collect_dir_entries(UBIFS_ROOT_INUM)?;
        for (name, inum, type_) in &entries {
            self.print_entry(name, inum, *type_, "", true)?;
        }
        Ok(())
    }

    fn print_entry(&mut self, name: &str, inum: &u64, type_: u8, prefix: &str, is_last: bool) -> Result<()> {
        let connector = if is_last { "└── " } else { "├── " };
        let continuation = if is_last { "    " } else { "│   " };
        println!("{}{}{}", prefix, connector, name);

        if type_ == 1 {
            // 目录 — 递归子项
            let entries = self.collect_dir_entries(*inum as u32)?;
            for (i, (sub_name, sub_inum, sub_type)) in entries.iter().enumerate() {
                let last = i == entries.len() - 1;
                let new_prefix = format!("{}{}", prefix, continuation);
                self.print_entry(sub_name, sub_inum, *sub_type, &new_prefix, last)?;
            }
        }
        Ok(())
    }

    /// 收集指定 inum 下所有目录项
    pub fn collect_dir_entries(&mut self, inum: u32) -> Result<Vec<(String, u64, u8)>> {
        let nodes = self.read_leaf_nodes_by_key(|k| k.inum == inum && k.ityp == KeyType::DirEntry)?;
        let mut entries: Vec<(String, u64, u8)> = nodes
            .iter()
            .filter_map(|n| {
                let de = n.as_any().downcast_ref::<UbiFsDirEntry>()?;
                Some((
                    String::from_utf8_lossy(&de.name).to_string(),
                    de.inum,
                    de.type_,
                ))
            })
            .collect();
        // 按名称排序
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(entries)
    }

    // ── 查找文件 ──────────────────────────────────────────

    /// 根据路径查找文件 inode 号，返回 (inode_node, inum)
    pub fn find_file(&mut self, path: &str) -> Result<Option<Box<dyn UbiFsNode>>> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        if parts.is_empty() {
            // 空路径 = 根
            let nodes = self.read_leaf_nodes_by_key(|k| k.inum == UBIFS_ROOT_INUM && k.ityp == KeyType::Inode)?;
            return Ok(nodes.into_iter().next());
        }

        let mut current_inum = UBIFS_ROOT_INUM;
        for part in &parts {
            let hash = name_hash(part.as_bytes());
            let nodes = self.read_leaf_nodes_by_key(|k| {
                k.inum == current_inum && k.ityp == KeyType::DirEntry && k.value == hash
            })?;

            // 精确匹配名称
            let mut found = false;
            for n in &nodes {
                let de = n.as_any().downcast_ref::<UbiFsDirEntry>()
                    .ok_or(UbiDumpError::ParseError("类型错误: 预期目录项".to_string()))?;
                if de.name == part.as_bytes() {
                    current_inum = de.inum as u32;
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(None);
            }
        }

        // 返回最终 inode
        let nodes = self.read_leaf_nodes_by_key(|k| k.inum == current_inum && k.ityp == KeyType::Inode)?;
        Ok(nodes.into_iter().next())
    }

    // ── 导出文件 ──────────────────────────────────────────

    /// 将 inode 对应的文件内容写入 output
    pub fn export_file(&mut self, target_inum: u64, output: &mut dyn Write) -> Result<()> {
        let nodes = self.read_leaf_nodes_by_key(|k| {
            k.inum == target_inum as u32 && k.ityp == KeyType::Data
        })?;

        // 按 key.value (块号) 排序
        let mut data_nodes: Vec<(u32, &UbiFsData)> = nodes
            .iter()
            .filter_map(|n| {
                let d = n.as_any().downcast_ref::<UbiFsData>()?;
                Some((d.key.value, d))
            })
            .collect();
        data_nodes.sort_by_key(|(block, _)| *block);

        for (_block, d) in &data_nodes {
            // data 节点中的 data 字段已经在 parse 阶段解压过
            output.write_all(&d.data)?;
        }
        Ok(())
    }

    // ── 辅助方法 ──────────────────────────────────────────

    /// 打印超级块和主节点信息
    pub fn dump_fs(&self) -> Result<()> {
        if let Some(sb) = &self.sb {
            println!("超级块: {}", sb);
        }
        if let Some(mst) = &self.mst {
            println!("主节点: {}", mst);
        }
        Ok(())
    }

    /// 递归打印 B 树
    pub fn print_recursive(&mut self, node: Box<dyn UbiFsNode>, level: u32) -> Result<()> {
        match node.get_node_type() {
            NodeType::Index => {
                let idx = node.as_any().downcast_ref::<UbiFsIndex>()
                    .ok_or(UbiDumpError::ParseError("类型错误".to_string()))?;
                let indent = "  ".repeat(level as usize);
                println!("{}{}", indent, idx);
                for b in &idx.branches {
                    println!("{}  {}", indent, b);
                    let child = self.read_node(b.lnum, b.offs)?;
                    self.print_recursive(child, level + 1)?;
                }
            }
            _ => {
                let indent = "  ".repeat(level as usize);
                println!("{}{}", indent, node);
            }
        }
        Ok(())
    }

    /// 转储 B 树
    pub fn dump_tree(&mut self) -> Result<()> {
        if let Some(root) = &self.root {
            let mut root_idx = UbiFsIndex::new();
            root_idx.branches = root.branches.clone();
            root_idx.child_cnt = root.child_cnt;
            root_idx.level = root.level;
            self.print_recursive(Box::new(root_idx), 0)?;
        }
        Ok(())
    }
}
