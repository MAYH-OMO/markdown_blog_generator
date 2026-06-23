use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

/// 定义可在线程间安全传递的闭包类型
type Job = Box<dyn FnOnce() + Send + 'static>;

/// 线程池通信指令枚举
enum Message {
    NewJob(Job),
    Terminate, // 毒丸机制 (Poison Pill)：通知线程安全退出
}

/// 高并发原生多线程调度池
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Message>>,
}

impl ThreadPool {
    /// 初始化并预热线程池
    /// 
    /// # 参数
    /// * `size` - 初始化的工作线程数。建议设置为 CPU 核心数的 1.5 - 2 倍。
    /// 
    /// # Panics
    /// 如果 `size` 为 0 将触发严重异常。
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "线程池规模必须大于 0，否则无法调度任务。");

        let (sender, receiver) = mpsc::channel();
        // 将接收端包裹在 Arc<Mutex<T>> 中，以便在多个工作线程间安全共享所有权和可变借用
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// 向线程池投递异步任务
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        if let Some(sender) = &self.sender {
            // 发送任务到信道，工作线程将竞争获取锁并执行
            sender.send(Message::NewJob(job)).unwrap_or_else(|e| {
                eprintln!("⚠️ [线程池错误] 无法分发任务: {}", e);
            });
        }
    }
}

/// 实现自定义清理逻辑，确保系统退出时所有请求被完整处理
impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("🛑 收到停机指令，正在向所有工作线程发送终结信号...");

        // 1. 发送与工作线程数量相等的 Terminate 信号
        if let Some(sender) = self.sender.take() {
            for _ in &self.workers {
                sender.send(Message::Terminate).unwrap();
            }
        }

        // 2. 阻塞主线程，等待所有工作线程完成当前任务后安全退出
        for worker in &mut self.workers {
            println!("⏳ 等待工作线程 {} 安全关闭...", worker.id);
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
        println!("✅ 所有工作线程已安全回收，网络层关闭。");
    }
}

/// 工作线程生命周期包装器
struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Message>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            // 获取互斥锁并立即接收消息
            let message = receiver.lock().unwrap().recv();

            match message {
                Ok(Message::NewJob(job)) => {
                    // println!("⚙️ 工作线程 {} 竞争到了新请求，开始执行解析。", id);
                    job();
                }
                Ok(Message::Terminate) => {
                    println!("🔌 工作线程 {} 收到毒丸指令，正在终止循环。", id);
                    break;
                }
                Err(_) => {
                    eprintln!("🔥 工作线程 {} 与调度中枢失去连接，强制下线。", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_thread_pool_concurrency() {
        let pool = ThreadPool::new(4);
        let atomic_counter = Arc::new(AtomicUsize::new(0));

        // 极限压测：瞬间投递 1000 个任务
        for _ in 0..1000 {
            let counter_clone = Arc::clone(&atomic_counter);
            pool.execute(move || {
                // 模拟网络 I/O 延迟
                thread::sleep(Duration::from_micros(10));
                counter_clone.fetch_add(1, Ordering::SeqCst);
            });
        }

        // 给予足够的时间让线程池消化任务
        thread::sleep(Duration::from_millis(500));
        assert_eq!(atomic_counter.load(Ordering::SeqCst), 1000);
    }
}