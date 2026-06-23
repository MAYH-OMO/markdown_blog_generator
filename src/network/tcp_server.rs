//! 知识库原生 TCP 服务器终极版
//! 深度集成了 MPSC 多线程池、RwLock 并发 LRU 缓存系统，以及 Prometheus 系统运行时探针

use super::cache::ConcurrentLruCache;
use super::http_parser::{HttpMethod, HttpRequest, HttpResponse};
use super::telemetry::MetricsRegistry;
use super::thread_pool::ThreadPool;

use std::fs;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

/// Markdown Blog Generator 终极原生 TCP 引擎
pub struct LiveServer {
    port: u16,
    public_dir: String,
    // 挂载线程安全的 LRU 并发缓存组件
    cache: ConcurrentLruCache,
    // 挂载系统运行时遥测探针矩阵
    metrics: MetricsRegistry,
}

impl LiveServer {
    /// 初始化服务器并分配核心中间件资源
    pub fn new(port: u16, public_dir: &str) -> Self {
        Self {
            port,
            public_dir: public_dir.to_string(),
            // 初始化容量为 500 的内存缓存池，应对极高并发请求
            cache: ConcurrentLruCache::new(500),
            // 初始化全量监控矩阵
            metrics: MetricsRegistry::new(),
        }
    }

    /// 启动监听、多线程分发事件循环与监控流水线
    pub fn run(&self) {
        let address = format!("0.0.0.0:{}", self.port);
        let listener = match TcpListener::bind(&address) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("❌ 致命错误：无法绑定到端口 {}。详情: {}", self.port, e);
                std::process::exit(1);
            }
        };

        println!("============================================================");
        println!("🚀 知识可视化原生 TCP 引擎 (工业级终极版) 启动成功！");
        println!("👉 站点访问入口: http://127.0.0.1:{}", self.port);
        println!("📊 探针监控面板: http://127.0.0.1:{}/metrics", self.port);
        println!("⚡ LRU 热点缓存已挂载 | ⚛️ MPSC 并发调度池已就绪");
        println!("按 Ctrl+C 安全停止服务并触发优雅停机...");
        println!("============================================================");

        // 初始化工作线程池，分配 4 个常驻线程处理并发请求
        let pool = ThreadPool::new(4);

        // 使用 Arc 跨线程安全共享不可变/内部可变资源
        let shared_dir = Arc::new(self.public_dir.clone());
        let shared_cache = self.cache.clone();
        let shared_metrics = self.metrics.clone();

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let dir = Arc::clone(&shared_dir);
                    let cache = shared_cache.clone();
                    let metrics = shared_metrics.clone();

                    // 将连接所有权安全转移至工作线程的闭包中异步处理
                    pool.execute(move || {
                        Self::route_and_handle(stream, &dir, cache, metrics);
                    });
                }
                Err(e) => eprintln!("⚠️ 底层网络抖动：接收 TCP 连接失败: {}", e),
            }
        }
    }

    /// 核心状态机：请求路由、缓存穿透检测、物理文件映射与探针埋点
    fn route_and_handle(
        mut stream: TcpStream,
        public_dir: &str,
        cache: ConcurrentLruCache,
        metrics: MetricsRegistry,
    ) {
        let start_time = Instant::now();
        metrics.total_requests.fetch_add(1, Ordering::Relaxed);

        // 1. 调用手写 HTTP 解析器提取原生字节流
        let request = match HttpRequest::parse(&mut stream) {
            Ok(req) => req,
            Err(_) => {
                metrics.failed_requests.fetch_add(1, Ordering::Relaxed);
                let _ = stream.write_all(b"HTTP/1.1 400 BAD REQUEST\r\n\r\n");
                return;
            }
        };

        if request.method != HttpMethod::GET {
            metrics.failed_requests.fetch_add(1, Ordering::Relaxed);
            let res = HttpResponse::build(405, "METHOD NOT ALLOWED", "text/plain", "Only GET requests are allowed.");
            let _ = stream.write_all(res.as_bytes());
            return;
        }

        let safe_uri = request.uri.split('?').next().unwrap_or("/");

        // ==========================================
        // 🚀 核心扩展：系统运行时监控拦截层 (Telemetry)
        // ==========================================
        if safe_uri == "/metrics" {
            let metrics_body = metrics.dump_metrics();
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain; version=0.0.4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                metrics_body.len()
            );
            
            if stream.write_all(header.as_bytes()).is_ok() {
                let _ = stream.write_all(metrics_body.as_bytes());
                metrics.successful_requests.fetch_add(1, Ordering::Relaxed);
            }
            
            // 记录耗时并直接返回
            let elapsed = start_time.elapsed().as_micros() as u64;
            metrics.record_latency(elapsed);
            return;
        }

        // ==========================================
        // 🛡️ 路由清洗与静态资源映射
        // ==========================================
        let file_path = if safe_uri == "/" { "/index.html" } else { safe_uri };

        // 严防跨目录遍历攻击 (Directory Traversal)
        if file_path.contains("..") {
            metrics.failed_requests.fetch_add(1, Ordering::Relaxed);
            let _ = stream.write_all(HttpResponse::build_404().as_bytes());
            return;
        }

        let cache_key = file_path.to_string();

        // ==========================================
        // ⚡ LRU 内存缓存穿透拦截层
        // ==========================================
        if let Some(cached_entry) = cache.get(&cache_key) {
            metrics.cache_hits.fetch_add(1, Ordering::Relaxed);
            metrics.successful_requests.fetch_add(1, Ordering::Relaxed);
            
            let elapsed_us = start_time.elapsed().as_micros() as u64;
            metrics.record_latency(elapsed_us);
            
            println!("🟢 [HIT]  {} ({} µs) - 极速内存响应", cache_key, elapsed_us);
            
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nX-Cache: HIT\r\n\r\n",
                cached_entry.content_type,
                cached_entry.payload.len()
            );
            if stream.write_all(header.as_bytes()).is_ok() {
                let _ = stream.write_all(&cached_entry.payload);
            }
            let _ = stream.flush();
            return;
        }

        // ==========================================
        // 🐌 缓存未命中（Cache Miss）：执行物理磁盘 I/O 并回填
        // ==========================================
        metrics.cache_misses.fetch_add(1, Ordering::Relaxed);
        let full_path = Path::new(public_dir).join(file_path.trim_start_matches('/'));

        match fs::read(&full_path) {
            Ok(contents) => {
                let mime_type = Self::infer_mime_type(&full_path).to_string();
                
                // 异步将新数据刷入并发 LRU 缓存池
                cache.insert(cache_key.clone(), contents.clone(), mime_type.clone());
                metrics.successful_requests.fetch_add(1, Ordering::Relaxed);

                let elapsed_us = start_time.elapsed().as_micros() as u64;
                metrics.record_latency(elapsed_us);
                
                println!("🔴 [MISS] {} ({} µs) - 磁盘读取并载入内存池", cache_key, elapsed_us);

                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nX-Cache: MISS\r\n\r\n",
                    mime_type,
                    contents.len()
                );
                
                if stream.write_all(header.as_bytes()).is_ok() {
                    let _ = stream.write_all(&contents);
                }
            }
            Err(_) => {
                metrics.failed_requests.fetch_add(1, Ordering::Relaxed);
                let _ = stream.write_all(HttpResponse::build_404().as_bytes());
            }
        }
        let _ = stream.flush();
    }

    /// 嗅探文件后缀推断 MIME 媒体类型，确保浏览器完成正常渲染
    fn infer_mime_type(path: &Path) -> &str {
        match path.extension().and_then(|s| s.to_str()) {
            Some("html") | Some("htm") => "text/html; charset=UTF-8",
            Some("css") => "text/css",
            Some("js") => "application/javascript",
            Some("json") => "application/json",
            Some("png") => "image/png",
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("svg") => "image/svg+xml",
            Some("ico") => "image/x-icon",
            Some("woff") | Some("woff2") | Some("ttf") => "font/woff2",
            _ => "application/octet-stream", // 兜底安全流
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_server_mime_inference() {
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("index.html")), "text/html; charset=UTF-8");
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("app.css")), "text/css");
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("logo.svg")), "image/svg+xml");
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("unknown.xyz")), "application/octet-stream");
    }
}