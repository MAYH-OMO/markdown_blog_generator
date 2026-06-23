//! 纯手写的高性能布隆过滤器 (Bloom Filter)
//! 利用自定义哈希函数实现 O(1) 的防穿透查询，前置拦截无效的倒排检索

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// 工业级布隆过滤器，基于位数组（Bitset）构建
pub struct BloomFilter {
    bit_array: Vec<u64>,
    num_bits: usize,
    num_hashes: u32,
}

impl BloomFilter {
    /// 初始化布隆过滤器
    /// expected_items: 预估存入的知识点数量
    /// false_positive_rate: 期望的容错率 (如 0.01 表示 1%)
    pub fn new(expected_items: usize, false_positive_rate: f64) -> Self {
        // 计算最优的位数组长度 m = - (n * ln(p)) / (ln(2)^2)
        let n = expected_items as f64;
        let m = -(n * false_positive_rate.ln()) / (std::f64::consts::LN_2.powi(2));
        let num_bits = m.ceil() as usize;

        // 计算最优的哈希函数个数 k = (m / n) * ln(2)
        let k = (m / n) * std::f64::consts::LN_2;
        let num_hashes = k.ceil() as u32;

        let vec_len = (num_bits + 63) / 64; // 使用 u64 作为基础存储块

        Self {
            bit_array: vec![0; vec_len],
            num_bits,
            num_hashes,
        }
    }

    /// 使用经典的 FNV-1a 算法产生基础哈希值（纯手写哈希）
    fn fnv1a_hash(data: &str) -> u64 {
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in data.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }

    /// 使用标准库 hasher 产生第二个哈希值
    fn std_hash(data: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        hasher.finish()
    }

    /// 核心算法：利用双哈希模拟多哈希函数的伪随机分布
    /// 公式: h_i(x) = (h1(x) + i * h2(x)) % m
    fn get_hash_indices(&self, item: &str) -> Vec<usize> {
        let h1 = Self::fnv1a_hash(item);
        let h2 = Self::std_hash(item);
        let mut indices = Vec::with_capacity(self.num_hashes as usize);

        for i in 0..self.num_hashes {
            let combined = h1.wrapping_add((i as u64).wrapping_mul(h2));
            indices.push((combined % (self.num_bits as u64)) as usize);
        }
        indices
    }

    /// 将文档标识符或提取出的关键词压入过滤器
    pub fn insert(&mut self, item: &str) {
        let indices = self.get_hash_indices(item);
        for idx in indices {
            let vec_idx = idx / 64;
            let bit_idx = idx % 64;
            // 通过位运算 (OR) 将对应的比特位置为 1
            self.bit_array[vec_idx] |= 1 << bit_idx;
        }
    }

    /// 极速校验关键词是否存在
    /// 返回 true 代表“可能存在”，返回 false 代表“绝对不存在”
    pub fn contains(&self, item: &str) -> bool {
        let indices = self.get_hash_indices(item);
        for idx in indices {
            let vec_idx = idx / 64;
            let bit_idx = idx % 64;
            // 通过位运算 (AND) 检查对应的比特位是否为 0
            if (self.bit_array[vec_idx] & (1 << bit_idx)) == 0 {
                return false;
            }
        }
        true
    }

    /// 获取内存占用统计（字节）
    pub fn memory_usage(&self) -> usize {
        self.bit_array.len() * 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bloom_filter_accuracy() {
        let mut filter = BloomFilter::new(1000, 0.01);
        filter.insert("rust");
        filter.insert("high_concurrency");
        
        assert!(filter.contains("rust"));
        assert!(filter.contains("high_concurrency"));
        // 测试绝对不存在的值
        assert!(!filter.contains("python"));
        assert!(!filter.contains("java"));
    }
}