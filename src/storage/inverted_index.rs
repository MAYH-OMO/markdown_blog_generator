use std::collections::{HashMap, HashSet};
use super::b_plus_tree::BPlusTree;
use super::wal::{WriteAheadLog, LogEntry};

/// 文档打分结果封装
#[derive(Debug, PartialEq, Clone)]
pub struct SearchHit {
    pub doc_id: String,
    pub score: f64,
}

/// 高阶知识搜索系统，集成了 B+ 树索引与 TF-IDF 算法
pub struct SearchEngine {
    index_tree: BPlusTree,
    document_count: usize,
    // 记录每个词在多少个文档中出现过 (用于计算 IDF)
    doc_freq: HashMap<String, usize>,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self {
            index_tree: BPlusTree::new(32),
            document_count: 0,
            doc_freq: HashMap::new(),
        }
    }

    /// 将文档粉碎并挂载到底层 B+ 树和频率映射表中
    pub fn index_document(&mut self, doc_id: &str, content: &str) {
        self.document_count += 1;
        let mut local_tf: HashMap<String, usize> = HashMap::new();

        // 简单的词法清洗与分词
        let clean_content = content.replace(|c: char| !c.is_alphanumeric() && !c.is_whitespace(), " ");
        for word in clean_content.split_whitespace() {
            if word.len() > 1 { // 过滤单字符无意义词汇
                *local_tf.entry(word.to_lowercase()).or_insert(0) += 1;
            }
        }

        // 更新全局状态并写入 B+ 树
        for (term, freq) in local_tf {
            *self.doc_freq.entry(term.clone()).or_insert(0) += 1;
            
            // 为了兼顾 B+ 树的 values 存储，将 "文档ID:词频" 序列化后存入
            let value_payload = format!("{}:{}", doc_id, freq);
            self.index_tree.insert(term, value_payload);
        }
    }

    /// 布尔 AND 搜索结合基础打分排序
    pub fn search(&self, query: &str) -> Vec<SearchHit> {
        let terms: Vec<String> = query.split_whitespace().map(|s| s.to_lowercase()).collect();
        if terms.is_empty() { return Vec::new(); }

        let mut hit_map: HashMap<String, f64> = HashMap::new();
        let mut first_term = true;

        for term in terms {
            // 从底层 B+ 树中极速获取数据
            if let Some(payloads) = self.index_tree.search(&term) {
                let mut current_term_docs = HashSet::new();
                
                // IDF 计算: log(总文档数 / 包含该词的文档数)
                let df = *self.doc_freq.get(&term).unwrap_or(&1);
                let idf = (self.document_count as f64 / df as f64).ln();

                for payload in payloads {
                    let parts: Vec<&str> = payload.split(':').collect();
                    if parts.len() == 2 {
                        let doc = parts[0].to_string();
                        let tf: f64 = parts[1].parse().unwrap_or(0.0);
                        let tf_idf_score = tf * idf;

                        current_term_docs.insert(doc.clone());

                        if first_term {
                            hit_map.insert(doc, tf_idf_score);
                        } else if let Some(score) = hit_map.get_mut(&doc) {
                            *score += tf_idf_score;
                        }
                    }
                }

                // AND 逻辑：求交集，剔除不包含当前 term 的文档
                if !first_term {
                    hit_map.retain(|doc, _| current_term_docs.contains(doc));
                }
                first_term = false;
            } else {
                // 有一个词没查到，布尔 AND 直接返回空
                return Vec::new();
            }
        }

        let mut results: Vec<SearchHit> = hit_map.into_iter().map(|(doc_id, score)| {
            SearchHit { doc_id, score }
        }).collect();

        // 根据相关性得分进行降序排序
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tf_idf_scoring_and_boolean_and() {
        let mut engine = SearchEngine::new();
        engine.index_document("D1", "rust is memory safe and fast");
        engine.index_document("D2", "c++ is fast but rust is safer");
        engine.index_document("D3", "python is slow");

        // 搜索单词
        let res = engine.search("rust");
        assert_eq!(res.len(), 2);
        
        // 搜索布尔 AND，同时满足 rust 和 fast
        let and_res = engine.search("rust fast");
        assert_eq!(and_res.len(), 2);

        // 搜索不存在的组合
        let empty_res = engine.search("python fast");
        assert_eq!(empty_res.len(), 0);
    }
}