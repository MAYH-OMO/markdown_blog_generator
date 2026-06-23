#![allow(dead_code, unused_imports, unused_variables)]

mod analyzer;
mod cli;
mod error;
mod network;
mod parser;
mod storage;

use analyzer::KnowledgeGraph;
use cli::{ArgParser, CliCommand, SystemValidator};
use error::EngineError;
use network::LiveServer;
use parser::{HtmlEmitter, MarkdownParser};
use storage::{LogEntry, SearchEngine, WriteAheadLog};

use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use regex::Regex;

fn main() {
    if let Err(e) = run_blog_engine() {
        eprintln!("\n❌ 博客生成器运行期发生致命异常: {}", e);
        std::process::exit(1);
    }
}

fn run_blog_engine() -> Result<(), EngineError> {
    let config = ArgParser::parse_args().map_err(EngineError::CliError)?;

    if config.command == CliCommand::Help {
        ArgParser::print_help();
        return Ok(());
    }

    if config.command == CliCommand::Version {
        println!("Markdown Blog Generator v0.1.0 - 纯后端静态博客编译引擎");
        return Ok(());
    }

    SystemValidator::validate_source_dir(&config.source_dir).map_err(EngineError::CliError)?;
    SystemValidator::validate_port(config.port).map_err(EngineError::CliError)?;

    match config.command {
        CliCommand::Build => {
            println!("⚙️ 启动 Markdown 静态博客全量编译流水线...");
            build_blog_site(&config.source_dir, &config.output_dir)?;
            println!("🎉 博客站点实例与底层检索倒排索引全部构建完毕！");
        }
        CliCommand::Search(keyword) => {
            println!("🔍 正在挂载底层 B+ 树索引并执行博客内容布尔检索...");
            let engine = build_search_index_in_memory(&config.source_dir)?;
            let results = engine.search(&keyword);
            
            println!("======================================");
            println!("🎯 搜索关键词: [{}]", keyword);
            if results.is_empty() {
                println!("📭 博客数据库中未匹配到相关结果。");
            } else {
                println!("✅ 命中目标！按照 TF-IDF 权重得分降序排列：");
                for hit in results {
                    println!("  👉 文章ID: {:<15} | 权重得分: {:.4}", hit.doc_id, hit.score);
                }
            }
            println!("======================================");
        }
        CliCommand::Serve => {
            // 拉起原生 TCP 监听与 LRU 并发缓存池
            let server = LiveServer::new(config.port, &config.output_dir);
            server.run();
        }
        _ => {}
    }

    Ok(())
}

/// 执行博客站点的全量编译流转
fn build_blog_site(source_dir: &str, output_dir: &str) -> Result<(), EngineError> {
    fs::create_dir_all(output_dir)?;

    let mut wal = WriteAheadLog::new(output_dir)?;
    let mut search_engine = SearchEngine::new();
    let mut graph_engine = KnowledgeGraph::new();
    let link_regex = Regex::new(r"\[\[(.*?)\]\]").unwrap();

    for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            let doc_id = path.file_stem().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(path)?;

            wal.append(LogEntry::InsertDoc(doc_id.clone(), path.to_string_lossy().to_string()))?;

            let parser = MarkdownParser::new(&content);
            let ast_doc = parser.parse();
            let html_output = HtmlEmitter::emit_document(&ast_doc);
            
            // 注入通用 HTML 博客外壳，标注 2026 年底栏
            let final_html = wrap_html(&doc_id, &html_output);
            let output_path = Path::new(output_dir).join(format!("{}.html", doc_id));
            fs::write(output_path, final_html)?;

            search_engine.index_document(&doc_id, &content);

            for cap in link_regex.captures_iter(&content) {
                let target = cap[1].trim();
                if !target.is_empty() {
                    graph_engine.add_edge(&doc_id, target);
                }
            }

            println!("✅ 成功编译并索引博客文章: {}.md", doc_id);
        }
    }

    println!("\n🧠 [算法层] 正在运行 Tarjan 算法检测博客内链闭环...");
    let sccs = graph_engine.find_scc();
    println!("  -> 检测到 {} 个文章交叉引用群组。", sccs.len());

    Ok(())
}

fn build_search_index_in_memory(source_dir: &str) -> Result<SearchEngine, EngineError> {
    let mut search_engine = SearchEngine::new();
    for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            let doc_id = path.file_stem().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(path)?;
            search_engine.index_document(&doc_id, &content);
        }
    }
    Ok(search_engine)
}

fn wrap_html(title: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <title>{}</title>
    <style>
        body {{ font-family: 'Segoe UI', sans-serif; max-width: 800px; margin: 40px auto; line-height: 1.6; color: #333; }}
        a.knowledge-node {{ color: #007BFF; text-decoration: none; font-weight: bold; border-bottom: 1px dashed #007BFF; }}
        pre {{ background: #282c34; color: #abb2bf; padding: 15px; border-radius: 5px; overflow-x: auto; }}
        footer {{ margin-top: 50px; text-align: center; color: #777; font-size: 0.9em; border-top: 1px solid #eee; padding-top: 20px; }}
    </style>
</head>
<body>
    <header>
        <h1>Markdown Blog Generator</h1>
    </header>
    <article>{}</article>
    <footer>&copy; 2026 Markdown Blog Engine. All rights reserved.</footer>
</body>
</html>"#,
        title, content
    )
}