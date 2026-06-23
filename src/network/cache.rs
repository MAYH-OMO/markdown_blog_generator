//! 线程安全的高并发 LRU (最近最少使用) 内存缓存引擎
//! 专为知识库 TCP 预览服务器提供极速的热点页面回源支撑

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};

/// 缓存条目，记录缓存内容与命中次数
#[derive(Clone, Debug)]
pub struct CacheEntry {
    pub payload: Vec<u8>,
    pub content_type: String,
    pub hits: usize,
}

/// 支持并发读写的 LRU 页面缓存系统
#[derive(Clone)]
pub struct ConcurrentLruCache {
    capacity: usize,
    // RwLock 支持多线程并发读取，写时互斥
    map: Arc<RwLock<HashMap<String, CacheEntry>>>,
    // 维护访问顺序的双端队列
    order: Arc<RwLock<VecDeque<String>>>,
}

impl ConcurrentLruCache {
    /// 实例化一个新的 LRU 缓存容器
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "缓存容量必须大于 0");
        Self {
            capacity,
            map: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            order: Arc::new(RwLock::new(VecDeque::with_capacity(capacity))),
        }
    }

    /// 尝试从缓存中提取数据，若命中则刷新其活跃状态
    pub fn get(&self, key: &str) -> Option<CacheEntry> {
        let mut map_lock = self.map.write().unwrap();
        let mut order_lock = self.order.write().unwrap();

        if let Some(entry) = map_lock.get_mut(key) {
            entry.hits += 1;
            // 刷新 LRU 队列，将当前 key 移至队尾 (最近使用)
            if let Some(pos) = order_lock.iter().position(|x| x == key) {
                order_lock.remove(pos);
            }
            order_lock.push_back(key.to_string());
            
            return Some(entry.clone());
        }
        None
    }

    /// 插入新数据，若超出容量则淘汰最老的数据
    pub fn insert(&self, key: String, payload: Vec<u8>, content_type: String) {
        let mut map_lock = self.map.write().unwrap();
        let mut order_lock = self.order.write().unwrap();

        // 检查容量限制，执行 LRU 淘汰策略
        if map_lock.len() >= self.capacity && !map_lock.contains_key(&key) {
            if let Some(oldest_key) = order_lock.pop_front() {
                // println!("🗑️ LRU 缓存淘汰触发: {}", oldest_key);
                map_lock.remove(&oldest_key);
            }
        }

        // 如果键已存在，先从队列中移除
        if map_lock.contains_key(&key) {
            if let Some(pos) = order_lock.iter().position(|x| x == &key) {
                order_lock.remove(pos);
            }
        }

        // 压入新数据
        order_lock.push_back(key.clone());
        map_lock.insert(key, CacheEntry {
            payload,
            content_type,
            hits: 1,
        });
    }

    /// 获取缓存内部状态统计信息
    pub fn stats(&self) -> (usize, usize) {
        let map_lock = self.map.read().unwrap();
        let total_hits = map_lock.values().map(|e| e.hits).sum();
        (map_lock.len(), total_hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_lru_eviction_logic() {
        let cache = ConcurrentLruCache::new(2); // 容量为 2
        
        cache.insert("A".into(), b"dataA".to_vec(), "text".into());
        cache.insert("B".into(), b"dataB".to_vec(), "text".into());
        
        // 访问 A，使 A 变为最近使用
        assert!(cache.get("A").is_some());
        
        // 插入 C，此时最老的是 B，B 应被淘汰
        cache.insert("C".into(), b"dataC".to_vec(), "text".into());
        
        assert!(cache.get("A").is_some()); // A 还活着
        assert!(cache.get("C").is_some()); // C 刚进来的
        assert!(cache.get("B").is_none()); // B 被干掉了
    }

    #[test]
    fn test_concurrent_access() {
        let cache = ConcurrentLruCache::new(100);
        let cache_clone = cache.clone();

        let handle = thread::spawn(move || {
            for i in 0..50 {
                cache_clone.insert(format!("key{}", i), vec![0], "text".into());
            }
        });

        for i in 50..100 {
            cache.insert(format!("key{}", i), vec![0], "text".into());
        }

        handle.join().unwrap();
        assert_eq!(cache.stats().0, 100);
    }
}