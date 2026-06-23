use std::fs;
use std::process::Command;
use std::path::Path;

/// 黑盒集成测试：模拟用户真实终端执行系统链路
#[test]
fn test_full_pipeline_compilation() {
    // 1. 创建沙箱测试环境
    let test_source = "tests_content";
    let test_output = "tests_public";
    
    let _ = fs::remove_dir_all(test_source);
    let _ = fs::remove_dir_all(test_output);
    fs::create_dir_all(test_source).unwrap();

    // 2. 注入包含强连通分量 (环) 和多词检索特征的测试数据
    fs::write(
        format!("{}/node_a.md", test_source),
        "# 节点A\n这里引用了 [[node_b]]，包含 Rust 和高并发。",
    ).unwrap();
    
    fs::write(
        format!("{}/node_b.md", test_source),
        "# 节点B\n这里引用回了 [[node_a]] 形成闭环。同样支持 Rust。",
    ).unwrap();

    // 3. 拦截二进制入口，模拟执行 cargo run -- build -s ...
    let status = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("build")
        .arg("-s")
        .arg(test_source)
        .arg("-o")
        .arg(test_output)
        .status()
        .expect("无法启动引擎集成测试进程");

    assert!(status.success(), "引擎全量构建流水线失败");

    // 4. 验证引擎输出的持久化底层构件
    let html_a = fs::read_to_string(format!("{}/node_a.html", test_output)).unwrap();
    assert!(html_a.contains("<article>"));
    assert!(html_a.contains("class=\"knowledge-node\"")); // AST 语法树解析成功
    
    // 验证 WAL 日志落盘
    let wal_path = format!("{}/knowledge_engine_wal.log", test_output);
    assert!(Path::new(&wal_path).exists(), "Write-Ahead Log 丢失");

    // 5. 模拟终端执行 CLI TF-IDF 检索测试
    let search_output = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("search")
        .arg("Rust")
        .arg("-s")
        .arg(test_source)
        .output()
        .expect("无法启动检索引擎");

    let stdout = String::from_utf8_lossy(&search_output.stdout);
    assert!(stdout.contains("命中目标！"));
    assert!(stdout.contains("node_a"));
    assert!(stdout.contains("node_b"));

    // 6. 销毁沙箱环境
    let _ = fs::remove_dir_all(test_source);
    let _ = fs::remove_dir_all(test_output);
}