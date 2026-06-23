use std::cmp;
use std::collections::{HashMap, HashSet};

/// 知识库图谱引擎，管理所有文档节点的关联拓扑
pub struct KnowledgeGraph {
    pub adjacency_list: HashMap<String, Vec<String>>,
    pub nodes: HashSet<String>,
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            adjacency_list: HashMap::new(),
            nodes: HashSet::new(),
        }
    }

    /// 添加一条知识链接 (有向边: from -> to)
    pub fn add_edge(&mut self, from: &str, to: &str) {
        self.nodes.insert(from.to_string());
        self.nodes.insert(to.to_string());
        self.adjacency_list
            .entry(from.to_string())
            .or_insert_with(Vec::new)
            .push(to.to_string());
    }

    /// Tarjan 算法：查找图中的强连通分量 (Strongly Connected Components)
    /// 用于检测知识库中是否存在相互引用的“知识闭环”群组
    pub fn find_scc(&self) -> Vec<Vec<String>> {
        let mut index = 0;
        let mut stack: Vec<String> = Vec::new();
        let mut on_stack: HashSet<String> = HashSet::new();
        let mut indexes: HashMap<String, usize> = HashMap::new();
        let mut lowlinks: HashMap<String, usize> = HashMap::new();
        let mut sccs: Vec<Vec<String>> = Vec::new();

        for node in &self.nodes {
            if !indexes.contains_key(node) {
                self.tarjan_strongconnect(
                    node,
                    &mut index,
                    &mut stack,
                    &mut on_stack,
                    &mut indexes,
                    &mut lowlinks,
                    &mut sccs,
                );
            }
        }
        sccs
    }

    fn tarjan_strongconnect(
        &self,
        v: &str,
        index: &mut usize,
        stack: &mut Vec<String>,
        on_stack: &mut HashSet<String>,
        indexes: &mut HashMap<String, usize>,
        lowlinks: &mut HashMap<String, usize>,
        sccs: &mut Vec<Vec<String>>,
    ) {
        indexes.insert(v.to_string(), *index);
        lowlinks.insert(v.to_string(), *index);
        *index += 1;
        stack.push(v.to_string());
        on_stack.insert(v.to_string());

        if let Some(neighbors) = self.adjacency_list.get(v) {
            for w in neighbors {
                if !indexes.contains_key(w) {
                    self.tarjan_strongconnect(w, index, stack, on_stack, indexes, lowlinks, sccs);
                    let current_lowlink = *lowlinks.get(v).unwrap();
                    let neighbor_lowlink = *lowlinks.get(w).unwrap();
                    lowlinks.insert(v.to_string(), cmp::min(current_lowlink, neighbor_lowlink));
                } else if on_stack.contains(w) {
                    let current_lowlink = *lowlinks.get(v).unwrap();
                    let neighbor_index = *indexes.get(w).unwrap();
                    lowlinks.insert(v.to_string(), cmp::min(current_lowlink, neighbor_index));
                }
            }
        }

        if lowlinks.get(v) == indexes.get(v) {
            let mut scc = Vec::new();
            loop {
                let w = stack.pop().unwrap();
                on_stack.remove(&w);
                scc.push(w.clone());
                if w == v {
                    break;
                }
            }
            if scc.len() > 1 {
                sccs.push(scc);
            }
        }
    }

    /// PageRank 算法实现：分析知识节点的中心性权重
    /// `iterations` 迭代次数，`damping_factor` 阻尼系数（通常取 0.85）
    pub fn compute_pagerank(&self, iterations: usize, damping_factor: f64) -> HashMap<String, f64> {
        let num_nodes = self.nodes.len() as f64;
        let mut ranks: HashMap<String, f64> = self.nodes.iter()
            .map(|n| (n.clone(), 1.0 / num_nodes))
            .collect();

        // 预计算出度，避免在迭代中重复计算
        let mut out_degrees: HashMap<String, usize> = HashMap::new();
        for node in &self.nodes {
            let degree = self.adjacency_list.get(node).map_or(0, |neighbors| neighbors.len());
            out_degrees.insert(node.clone(), degree);
        }

        for _ in 0..iterations {
            let mut new_ranks: HashMap<String, f64> = HashMap::new();
            let base_rank = (1.0 - damping_factor) / num_nodes;

            for node in &self.nodes {
                let mut inbound_sum = 0.0;
                // 遍历寻找指向当前节点的所有前驱节点
                for (source, targets) in &self.adjacency_list {
                    if targets.contains(node) {
                        let source_rank = *ranks.get(source).unwrap();
                        let source_out_degree = *out_degrees.get(source).unwrap() as f64;
                        inbound_sum += source_rank / source_out_degree;
                    }
                }
                new_ranks.insert(node.clone(), base_rank + damping_factor * inbound_sum);
            }
            ranks = new_ranks;
        }

        ranks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tarjan_scc() {
        let mut graph = KnowledgeGraph::new();
        // 构建一个包含环的图: A -> B -> C -> A, 以及独立的 D -> E
        graph.add_edge("A", "B");
        graph.add_edge("B", "C");
        graph.add_edge("C", "A");
        graph.add_edge("D", "E");

        let sccs = graph.find_scc();
        assert_eq!(sccs.len(), 1); // 只有一个连通分量 (A, B, C) 大于1个节点
        assert!(sccs[0].contains(&"A".to_string()));
        assert!(sccs[0].contains(&"B".to_string()));
        assert!(sccs[0].contains(&"C".to_string()));
    }

    #[test]
    fn test_pagerank() {
        let mut graph = KnowledgeGraph::new();
        // 所有节点都指向核心节点 Hub
        graph.add_edge("N1", "Hub");
        graph.add_edge("N2", "Hub");
        graph.add_edge("N3", "Hub");

        let ranks = graph.compute_pagerank(20, 0.85);
        let hub_rank = *ranks.get("Hub").unwrap();
        let n1_rank = *ranks.get("N1").unwrap();
        
        // Hub 的权重应该显著大于普通节点
        assert!(hub_rank > n1_rank);
    }
}