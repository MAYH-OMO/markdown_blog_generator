use std::fs;
use std::process::Command;
use std::path::Path;

#[test]
fn test_blog_pipeline_compilation() {
    let test_source = "tests_blog_content";
    let test_output = "tests_blog_public";
    
    let _ = fs::remove_dir_all(test_source);
    let _ = fs::remove_dir_all(test_output);
    fs::create_dir_all(test_source).unwrap();

    fs::write(
        format!("{}/post_a.md", test_source),
        "# 我的第一篇博客\n这里引用了 [[post_b]]，包含 Rust 后端开发经验。",
    ).unwrap();
    
    fs::write(
        format!("{}/post_b.md", test_source),
        "# 第二篇博客\n这里引用回了 [[post_a]] 形成文章内链。这是静态博客的核心功能。",
    ).unwrap();

    let status = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("build")
        .arg("-s")
        .arg(test_source)
        .arg("-o")
        .arg(test_output)
        .status()
        .expect("无法启动博客引擎集成测试进程");

    assert!(status.success(), "博客引擎全量构建流水线失败");

    let html_a = fs::read_to_string(format!("{}/post_a.html", test_output)).unwrap();
    assert!(html_a.contains("<article>"));
    assert!(html_a.contains("class=\"knowledge-node\"")); 
    assert!(html_a.contains("2026 Markdown Blog Engine")); 
    
    let wal_path = format!("{}/knowledge_engine_wal.log", test_output);
    assert!(Path::new(&wal_path).exists(), "Write-Ahead Log 数据丢失");

    let search_output = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("search")
        .arg("Rust")
        .arg("-s")
        .arg(test_source)
        .output()
        .expect("无法启动博客检索引擎");

    let stdout = String::from_utf8_lossy(&search_output.stdout);
    assert!(stdout.contains("命中目标！"));
    assert!(stdout.contains("post_a"));

    let _ = fs::remove_dir_all(test_source);
    let _ = fs::remove_dir_all(test_output);
}