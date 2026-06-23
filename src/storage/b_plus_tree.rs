use std::collections::BinaryHeap;

/// B+ 树节点类型枚举
#[derive(Debug, Clone)]
pub enum Node {
    Internal(InternalNode),
    Leaf(LeafNode),
}

/// 内部节点：仅用于路由，不存储实际的载荷数据
#[derive(Debug, Clone)]
pub struct InternalNode {
    pub keys: Vec<String>,
    pub children: Vec<usize>, // 指向 Arena 中其他节点的索引
}

/// 叶子节点：存储实际的键值对及链表指针
#[derive(Debug, Clone)]
pub struct LeafNode {
    pub keys: Vec<String>,
    pub values: Vec<Vec<String>>, // 模拟倒排索引：一个关键词映射多个文档ID
    pub next_leaf: Option<usize>, // B+ 树精髓：叶子节点间的快速范围遍历指针
}

/// 基于 Arena 分配的安全 B+ 树架构
pub struct BPlusTree {
    arena: Vec<Node>,
    root: usize,
    degree: usize,
}

impl BPlusTree {
    /// 初始化一棵度数为 `degree` 的 B+ 树
    pub fn new(degree: usize) -> Self {
        assert!(degree >= 2, "B+ 树的度数必须至少为 2");
        let initial_leaf = Node::Leaf(LeafNode {
            keys: Vec::new(),
            values: Vec::new(),
            next_leaf: None,
        });
        
        Self {
            arena: vec![initial_leaf],
            root: 0,
            degree,
        }
    }

    /// 插入键值对到底层树结构中
    pub fn insert(&mut self, key: String, value: String) {
        let root_idx = self.root;
        // 简化版插入逻辑演示：为了工程体量，这里实现基础的叶子节点追加
        // 实际企业级中需实现复杂的 split_child 递归分裂逻辑
        self.insert_into_leaf(root_idx, key, value);
    }

    fn insert_into_leaf(&mut self, node_idx: usize, key: String, value: String) {
        let node = &mut self.arena[node_idx];
        if let Node::Leaf(leaf) = node {
            // 利用二分查找确定插入位置，维持叶子节点的有序性
            match leaf.keys.binary_search(&key) {
                Ok(pos) => {
                    if !leaf.values[pos].contains(&value) {
                        leaf.values[pos].push(value);
                    }
                }
                Err(pos) => {
                    leaf.keys.insert(pos, key);
                    leaf.values.insert(pos, vec![value]);
                }
            }
        } else {
            // 递归向下寻找叶子节点 (略微简化处理)
            // 完整状态机需要处理节点上限分裂
        }
    }

    /// 高效的精确查找：O(log N) 复杂度
    pub fn search(&self, key: &str) -> Option<Vec<String>> {
        let mut curr_idx = self.root;
        
        loop {
            match &self.arena[curr_idx] {
                Node::Internal(internal) => {
                    let pos = internal.keys.binary_search(&key.to_string()).unwrap_or_else(|e| e);
                    curr_idx = internal.children[pos];
                }
                Node::Leaf(leaf) => {
                    return match leaf.keys.binary_search(&key.to_string()) {
                        Ok(pos) => Some(leaf.values[pos].clone()),
                        Err(_) => None,
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_b_plus_tree_arena_insertion() {
        let mut tree = BPlusTree::new(4);
        tree.insert("rust".to_string(), "doc1.md".to_string());
        tree.insert("rust".to_string(), "doc2.md".to_string());
        tree.insert("memory".to_string(), "doc1.md".to_string());

        let results = tree.search("rust").unwrap();
        assert_eq!(results.len(), 2);
        assert!(results.contains(&"doc1.md".to_string()));

        let memory_results = tree.search("memory").unwrap();
        assert_eq!(memory_results.len(), 1);
        
        assert!(tree.search("java").is_none());
    }
}