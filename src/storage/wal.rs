use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

/// 预写式日志条目枚举：记录每一次对知识库的增删改操作
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LogEntry {
    /// 插入新文档 (文档ID, 文档路径)
    InsertDoc(String, String),
    /// 更新文档内容 (文档ID, 变更的时间戳)
    UpdateDoc(String, i64),
    /// 删除文档 (文档ID)
    DeleteDoc(String),
}

/// 预写式日志管理器 (Write-Ahead Log)
pub struct WriteAheadLog {
    log_file: File,
    file_path: String,
}

impl WriteAheadLog {
    /// 初始化并打开/创建 WAL 日志文件
    pub fn new(dir: &str) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let file_path = Path::new(dir).join("knowledge_engine_wal.log");
        
        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file_path)?;

        Ok(Self {
            log_file,
            file_path: file_path.to_string_lossy().into_owned(),
        })
    }

    /// 追加日志并强制刷入磁盘 (fsync)
    pub fn append(&mut self, entry: LogEntry) -> io::Result<()> {
        let json = serde_json::to_string(&entry)?;
        writeln!(self.log_file, "{}", json)?;
        // 关键底层调用：确保数据从 OS 缓冲区真正刷入物理磁盘
        self.log_file.sync_data()?;
        Ok(())
    }

    /// 崩溃恢复机制：读取并重演所有的操作日志
    pub fn recover(&self) -> io::Result<Vec<LogEntry>> {
        let file = File::open(&self.file_path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<LogEntry>(&line) {
                entries.push(entry);
            } else {
                eprintln!("⚠️ 发现损坏的 WAL 记录，跳过恢复该条目");
            }
        }
        
        println!("🔄 WAL 恢复完成，成功重演 {} 条底层数据指令。", entries.len());
        Ok(entries)
    }

    /// 安全清理归档日志 (Check-pointing)
    pub fn clear_log(&self) -> io::Result<()> {
        File::create(&self.file_path)?; // Truncate 操作
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wal_append_and_recover() {
        let test_dir = "test_wal_dir";
        let mut wal = WriteAheadLog::new(test_dir).unwrap();
        
        wal.append(LogEntry::InsertDoc("node1".into(), "/path/a".into())).unwrap();
        wal.append(LogEntry::DeleteDoc("node2".into())).unwrap();
        
        let recovered = wal.recover().unwrap();
        assert_eq!(recovered.len(), 2);
        
        if let LogEntry::InsertDoc(id, _) = &recovered[0] {
            assert_eq!(id, "node1");
        } else {
            panic!("解析日志类型错误");
        }
        
        wal.clear_log().unwrap();
        fs::remove_dir_all(test_dir).unwrap();
    }
}