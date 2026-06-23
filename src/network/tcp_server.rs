use super::http_parser::{HttpRequest, HttpResponse, HttpMethod};
use super::thread_pool::ThreadPool;
use std::fs;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;

/// Zhihui Weike 底层原生引擎服务器
pub struct LiveServer {
    port: u16,
    public_dir: String,
}

impl LiveServer {
    pub fn new(port: u16, public_dir: &str) -> Self {
        Self {
            port,
            public_dir: public_dir.to_string(),
        }
    }

    /// 启动监听与多线程分发事件循环
    pub fn run(&self) {
        let address = format!("0.0.0.0:{}", self.port);
        let listener = match TcpListener::bind(&address) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("❌ 致命错误：无法绑定到端口 {}。详情: {}", self.port, e);
                std::process::exit(1);
            }
        };

        println!("=============================================");
        println!("🚀 知识可视化原生 TCP 引擎启动成功！");
        println!("👉 请在浏览器访问: http://127.0.0.1:{}", self.port);
        println!("按 Ctrl+C 安全停止服务与索引库落盘...");
        println!("=============================================");

        // 初始化工作线程池，分配 4 个常驻线程处理并发请求
        let pool = ThreadPool::new(4);
        
        // 使用 Arc 跨线程共享公共目录路径
        let shared_dir = Arc::new(self.public_dir.clone());

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let dir = Arc::clone(&shared_dir);
                    // 将连接所有权转移至工作线程池中异步处理
                    pool.execute(move || {
                        Self::route_and_handle(stream, &dir);
                    });
                }
                Err(e) => eprintln!("⚠️ 底层网络抖动：接收连接失败: {}", e),
            }
        }
    }

    /// 请求路由与物理文件映射中枢
    fn route_and_handle(mut stream: TcpStream, public_dir: &str) {
        // 调用手写的 HTTP 解析器解析字节流
        let request = match HttpRequest::parse(&mut stream) {
            Ok(req) => req,
            Err(_) => {
                let _ = stream.write_all(b"HTTP/1.1 400 BAD REQUEST\r\n\r\n");
                return;
            }
        };

        // 引擎默认仅处理 GET 请求以读取静态编译后的知识库
        if request.method != HttpMethod::GET {
            let res = HttpResponse::build(405, "METHOD NOT ALLOWED", "text/plain", "Only GET is supported.");
            let _ = stream.write_all(res.as_bytes());
            return;
        }

        // 路由清洗：默认指向 index.html，防范目录穿越漏洞
        let safe_uri = request.uri.split('?').next().unwrap_or("/");
        let file_path = if safe_uri == "/" {
            "/index.html"
        } else {
            safe_uri
        };

        if file_path.contains("..") {
            let _ = stream.write_all(HttpResponse::build_404().as_bytes());
            return;
        }

        let full_path = Path::new(public_dir).join(file_path.trim_start_matches('/'));

        // 执行磁盘 I/O 并将二进制流推入 TCP 响应
        match fs::read(&full_path) {
            Ok(contents) => {
                let mime_type = Self::infer_mime_type(&full_path);
                // 拼接响应头
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    mime_type,
                    contents.len()
                );
                // 写入响应头
                if stream.write_all(header.as_bytes()).is_ok() {
                    // 写入响应体二进制流（支持图片、JS等）
                    let _ = stream.write_all(&contents);
                }
            }
            Err(_) => {
                let _ = stream.write_all(HttpResponse::build_404().as_bytes());
            }
        }
        let _ = stream.flush();
    }

    /// 简单的 MIME 嗅探器
    fn infer_mime_type(path: &Path) -> &str {
        match path.extension().and_then(|s| s.to_str()) {
            Some("html") | Some("htm") => "text/html; charset=UTF-8",
            Some("css") => "text/css",
            Some("js") => "application/javascript",
            Some("json") => "application/json",
            Some("png") => "image/png",
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("svg") => "image/svg+xml",
            _ => "application/octet-stream", // 兜底的二进制流
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_mime_type_inference() {
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("index.html")), "text/html; charset=UTF-8");
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("script.js")), "application/javascript");
        assert_eq!(LiveServer::infer_mime_type(&PathBuf::from("data.bin")), "application/octet-stream");
    }
}