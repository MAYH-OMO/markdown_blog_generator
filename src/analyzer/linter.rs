//! 博客静态语义分析与错词纠正引擎 (Semantic Linter & Spellchecker)
//! 纯手工打造的 NLP 分析流水线，集成动态规划编辑距离与 BK-Tree 度量空间检索
//! © 2026 Markdown Blog Generator Core

use std::collections::{HashMap, HashSet};
use std::cmp::min;

// ==========================================
// 1. 核心算法：Levenshtein 编辑距离 (动态规划)
// ==========================================

/// 计算两个字符串之间的编辑距离 (插入、删除、替换的最小操作数)
/// 采用 O(M*N) 动态规划算法，空间复杂度优化为 O(N)
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let len_a = a_chars.len();
    let len_b = b_chars.len();

    if len_a == 0 { return len_b; }
    if len_b == 0 { return len_a; }

    let mut cache: Vec<usize> = (0..=len_b).collect();
    let mut current = vec![0; len_b + 1];

    for i in 1..=len_a {
        current[0] = i;
        for j in 1..=len_b {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            current[j] = min(
                min(current[j - 1] + 1, cache[j] + 1), // 插入和删除
                cache[j - 1] + cost,                   // 替换
            );
        }
        cache.copy_from_slice(&current);
    }
    cache[len_b]
}

// ==========================================
// 2. 高阶数据结构：BK-树 (Burkhard-Keller Tree)
// ==========================================

/// BK-Tree 节点定义
#[derive(Debug, Clone)]
pub struct BKNode {
    pub word: String,
    // 键为到子节点的编辑距离，值为子节点指针
    pub children: HashMap<usize, Box<BKNode>>,
}

impl BKNode {
    pub fn new(word: String) -> Self {
        Self {
            word,
            children: HashMap::new(),
        }
    }
}

/// 专为拼写检查设计的度量空间树
pub struct BKTree {
    root: Option<Box<BKNode>>,
    size: usize,
}

impl BKTree {
    pub fn new() -> Self {
        Self { root: None, size: 0 }
    }

    /// 插入标准词汇库中的单词
    pub fn insert(&mut self, word: String) {
        let word = word.to_lowercase();
        if let Some(ref mut root) = self.root {
            Self::insert_recursive(root, word);
        } else {
            self.root = Some(Box::new(BKNode::new(word)));
        }
        self.size += 1;
    }

    fn insert_recursive(node: &mut BKNode, word: String) {
        if node.word == word { return; }
        let dist = levenshtein_distance(&node.word, &word);
        
        if let Some(child) = node.children.get_mut(&dist) {
            Self::insert_recursive(child, word);
        } else {
            node.children.insert(dist, Box::new(BKNode::new(word)));
        }
    }

    /// 在给定的容错距离 (tolerance) 内查找相似词汇
    pub fn search(&self, query: &str, tolerance: usize) -> Vec<(String, usize)> {
        let mut results = Vec::new();
        let query = query.to_lowercase();
        if let Some(ref root) = self.root {
            Self::search_recursive(root, &query, tolerance, &mut results);
        }
        // 按距离升序排列，推荐最接近的词
        results.sort_by(|a, b| a.1.cmp(&b.1));
        results
    }

    fn search_recursive(node: &BKNode, query: &str, tolerance: usize, results: &mut Vec<(String, usize)>) {
        let dist = levenshtein_distance(&node.word, query);
        
        if dist <= tolerance {
            results.push((node.word.clone(), dist));
        }

        // BK-Tree 核心剪枝定理：子节点距离必须在 [dist - tolerance, dist + tolerance] 之间
        let min_dist = if dist > tolerance { dist - tolerance } else { 1 };
        let max_dist = dist + tolerance;

        for d in min_dist..=max_dist {
            if let Some(child) = node.children.get(&d) {
                Self::search_recursive(child, query, tolerance, results);
            }
        }
    }

    /// 构建开发者常用的基础技术词库
    pub fn build_tech_dictionary() -> Self {
        let mut tree = Self::new();
        let dict = vec![
            "rust", "cargo", "memory", "safety", "concurrency", "thread",
            "tokio", "async", "await", "function", "variable", "mutable",
            "borrowing", "ownership", "lifetime", "pointer", "compile",
            "backend", "server", "database", "index", "graph", "node",
            "javascript", "python", "golang", "java", "system", "engine"
        ];
        for word in dict {
            tree.insert(word.to_string());
        }
        tree
    }
}

// ==========================================
// 3. 自然语言处理 (NLP) 与阅读指数统计
// ==========================================

#[derive(Debug, Default)]
pub struct TextMetrics {
    pub word_count: usize,
    pub sentence_count: usize,
    pub syllable_count: usize,
    pub reading_time_minutes: f64,
    pub flesch_kincaid_score: f64,
    pub flesch_kincaid_grade: f64,
}

pub struct ReadabilityAnalyzer;

impl ReadabilityAnalyzer {
    /// 全面分析 Markdown 提取出的纯文本
    pub fn analyze(text: &str) -> TextMetrics {
        let mut metrics = TextMetrics::default();
        let clean_text = text.trim();
        if clean_text.is_empty() { return metrics; }

        let sentences: Vec<&str> = clean_text.split(|c| c == '.' || c == '?' || c == '!').collect();
        metrics.sentence_count = sentences.iter().filter(|s| !s.trim().is_empty()).count();
        if metrics.sentence_count == 0 { metrics.sentence_count = 1; }

        let words: Vec<&str> = clean_text.split_whitespace().collect();
        metrics.word_count = words.len();
        
        for word in &words {
            metrics.syllable_count += Self::count_syllables(word);
        }

        // 成人平均阅读速度：238 词/分钟
        metrics.reading_time_minutes = (metrics.word_count as f64) / 238.0;

        // Flesch Reading Ease Formula
        // Score = 206.835 - 1.015 * (Total Words / Total Sentences) - 84.6 * (Total Syllables / Total Words)
        let words_per_sentence = metrics.word_count as f64 / metrics.sentence_count as f64;
        let syllables_per_word = metrics.syllable_count as f64 / metrics.word_count as f64;
        
        metrics.flesch_kincaid_score = 206.835 - (1.015 * words_per_sentence) - (84.6 * syllables_per_word);
        
        // Flesch-Kincaid Grade Level
        metrics.flesch_kincaid_grade = (0.39 * words_per_sentence) + (11.8 * syllables_per_word) - 15.59;

        metrics
    }

    /// 启发式音节计数器 (简化版)
    fn count_syllables(word: &str) -> usize {
        let word = word.to_lowercase();
        if word.len() <= 3 { return 1; }
        
        let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
        let mut count = 0;
        let mut prev_was_vowel = false;
        
        let chars: Vec<char> = word.chars().collect();
        for &c in &chars {
            let is_vowel = vowels.contains(&c);
            if is_vowel && !prev_was_vowel {
                count += 1;
            }
            prev_was_vowel = is_vowel;
        }
        
        // 排除词尾不发音的 'e'
        if chars.last() == Some(&'e') && count > 1 {
            count -= 1;
        }
        
        if count == 0 { 1 } else { count }
    }
}

// ==========================================
// 4. 博客静态检查调度中枢
// ==========================================

#[derive(Debug)]
pub struct LintReport {
    pub document_id: String,
    pub metrics: TextMetrics,
    pub spell_errors: Vec<(String, Vec<String>)>, // (错误词, 推荐列表)
    pub dead_links: Vec<String>,
}

pub struct BlogLinter {
    dictionary: BKTree,
    existing_nodes: HashSet<String>,
}

impl BlogLinter {
    pub fn new(existing_nodes: HashSet<String>) -> Self {
        Self {
            dictionary: BKTree::build_tech_dictionary(),
            existing_nodes,
        }
    }

    /// 对单篇文档执行全量语义 Lint 检查
    pub fn lint_document(&self, doc_id: &str, content: &str, extracted_links: &[String]) -> LintReport {
        let metrics = ReadabilityAnalyzer::analyze(content);
        let mut spell_errors = Vec::new();
        let mut dead_links = Vec::new();

        // 1. 死链检测
        for link in extracted_links {
            if !self.existing_nodes.contains(link) {
                dead_links.push(link.clone());
            }
        }

        // 2. 拼写模糊分析
        let words: Vec<&str> = content.split(|c: char| !c.is_alphabetic()).collect();
        for word in words {
            let w = word.trim().to_lowercase();
            if w.len() > 4 { // 仅检查大于4个字母的词汇
                let exact_match = self.dictionary.search(&w, 0);
                if exact_match.is_empty() {
                    // 单词不在字典中，查找编辑距离在 2 以内的候选项
                    let suggestions = self.dictionary.search(&w, 2);
                    if !suggestions.is_empty() {
                        let recs: Vec<String> = suggestions.into_iter().map(|(s, _)| s).collect();
                        // 去重防刷屏
                        if !spell_errors.iter().any(|(err_w, _)| err_w == &w) {
                            spell_errors.push((w.clone(), recs));
                        }
                    }
                }
            }
        }

        LintReport {
            document_id: doc_id.to_string(),
            metrics,
            spell_errors,
            dead_links,
        }
    }
}

// ==========================================
// 5. 极端算法测试与验证层
// ==========================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein_dp_matrix() {
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
        assert_eq!(levenshtein_distance("flaw", "lawn"), 2);
        assert_eq!(levenshtein_distance("rust", "rust"), 0);
        assert_eq!(levenshtein_distance("", "test"), 4);
    }

    #[test]
    fn test_bk_tree_metric_space() {
        let mut tree = BKTree::new();
        tree.insert("book".into());
        tree.insert("back".into());
        tree.insert("booklet".into());
        tree.insert("board".into());

        // 查找距离 "bool" 编辑距离小于等于 1 的词
        let res = tree.search("bool", 1);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, "book");
        assert_eq!(res[0].1, 1);
    }

    #[test]
    fn test_readability_algorithms() {
        let text = "Rust is a systems programming language that runs blazingly fast. It prevents segfaults and guarantees thread safety!";
        let metrics = ReadabilityAnalyzer::analyze(text);
        
        assert_eq!(metrics.sentence_count, 2);
        assert!(metrics.word_count > 10);
        assert!(metrics.reading_time_minutes > 0.0);
        assert!(metrics.flesch_kincaid_score > 0.0);
    }

    #[test]
    fn test_full_linter_pipeline() {
        let mut nodes = HashSet::new();
        nodes.insert("existing_post".to_string());
        
        let linter = BlogLinter::new(nodes);
        let content = "Learning ruts programming is fun. This links to [[ghost_post]].";
        let links = vec!["ghost_post".to_string()];
        
        let report = linter.lint_document("test_doc", content, &links);
        
        // 验证死链检测
        assert_eq!(report.dead_links.len(), 1);
        assert_eq!(report.dead_links[0], "ghost_post");
        
        // 验证模糊拼写推断 (ruts -> rust)
        let found_typo = report.spell_errors.iter().find(|(w, _)| w == "ruts");
        assert!(found_typo.is_some());
        let recs = &found_typo.unwrap().1;
        assert!(recs.contains(&"rust".to_string()));
    }
}