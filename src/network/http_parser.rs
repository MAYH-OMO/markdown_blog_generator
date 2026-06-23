use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;

#[derive(Debug, PartialEq)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    UNKNOWN(String),
}

/// 封装解析完毕的 HTTP 请求实体
#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub uri: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// 核心状态机：从原始 TCP 流中抽取 HTTP 报文结构
    pub fn parse(stream: &mut TcpStream) -> Result<Self, String> {
        let mut reader = BufReader::new(stream);
        let mut request_line = String::new();

        // 1. 读取请求行 (Request-Line)
        reader.read_line(&mut request_line).map_err(|e| e.to_string())?;
        if request_line.is_empty() {
            return Err("收到空请求".to_string());
        }

        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err("非法的 HTTP 请求行格式".to_string());
        }

        let method = match parts[0] {
            "GET" => HttpMethod::GET,
            "POST" => HttpMethod::POST,
            "PUT" => HttpMethod::PUT,
            "DELETE" => HttpMethod::DELETE,
            other => HttpMethod::UNKNOWN(other.to_string()),
        };
        let uri = parts[1].to_string();
        let version = parts[2].to_string();

        // 2. 循环读取请求头 (Headers)
        let mut headers = HashMap::new();
        loop {
            let mut header_line = String::new();
            reader.read_line(&mut header_line).map_err(|e| e.to_string())?;
            
            // 遇到空行 `\r\n` 说明 Header 结束，开始 Body 阶段
            if header_line == "\r\n" || header_line == "\n" {
                break;
            }

            if let Some((key, value)) = header_line.split_once(':') {
                headers.insert(key.trim().to_lowercase(), value.trim().to_string());
            }
        }

        // 3. 提取可能存在的实体内容 (Body)
        let mut body = Vec::new();
        if let Some(content_length) = headers.get("content-length") {
            if let Ok(len) = content_length.parse::<usize>() {
                let mut body_buffer = vec![0; len];
                reader.read_exact(&mut body_buffer).map_err(|e| e.to_string())?;
                body = body_buffer;
            }
        }

        Ok(Self {
            method,
            uri,
            version,
            headers,
            body,
        })
    }
}

/// 用于快速构建底层 TCP 写入的响应生成器
pub struct HttpResponse;

impl HttpResponse {
    pub fn build(status_code: u16, status_text: &str, content_type: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status_code,
            status_text,
            content_type,
            body.len(),
            body
        )
    }

    pub fn build_404() -> String {
        Self::build(404, "NOT FOUND", "text/html; charset=UTF-8", "<h1>404 Not Found</h1><p>Engine cannot locate the requested resource.</p>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_method_parsing() {
        // 由于需要模拟 TcpStream 较复杂，此测试针对响应构建引擎的边界测试
        let res = HttpResponse::build(200, "OK", "text/plain", "Hello");
        assert!(res.starts_with("HTTP/1.1 200 OK"));
        assert!(res.contains("Content-Length: 5"));
        assert!(res.ends_with("\r\n\r\nHello"));
    }
}