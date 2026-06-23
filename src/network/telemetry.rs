//! 系统级遥测与探针模块 (Telemetry)
//! 提供类似于 Prometheus 的运行时内部指标暴露，用于在终端进行高可用压测监控

use std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// 引擎运行时的高级探针监控矩阵
#[derive(Clone)]
pub struct MetricsRegistry {
    // 总请求量
    pub total_requests: Arc<AtomicUsize>,
    // 成功处理量 (HTTP 200)
    pub successful_requests: Arc<AtomicUsize>,
    // 404/400 失败量
    pub failed_requests: Arc<AtomicUsize>,
    // 累积处理耗时 (微秒)
    pub cumulative_latency_us: Arc<AtomicU64>,
    // LRU 缓存命中次数
    pub cache_hits: Arc<AtomicUsize>,
    // LRU 缓存穿透次数 (回源磁盘)
    pub cache_misses: Arc<AtomicUsize>,
    // 系统拉起的时间戳
    pub start_time: u64,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self {
            total_requests: Arc::new(AtomicUsize::new(0)),
            successful_requests: Arc::new(AtomicUsize::new(0)),
            failed_requests: Arc::new(AtomicUsize::new(0)),
            cumulative_latency_us: Arc::new(AtomicU64::new(0)),
            cache_hits: Arc::new(AtomicUsize::new(0)),
            cache_misses: Arc::new(AtomicUsize::new(0)),
            start_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }

    /// 记录一次 HTTP 请求的耗时
    pub fn record_latency(&self, duration_us: u64) {
        self.cumulative_latency_us.fetch_add(duration_us, Ordering::Relaxed);
    }

    /// 格式化为标准的纯文本指标格式 (可对接外部 Dashboard)
    pub fn dump_metrics(&self) -> String {
        let req_total = self.total_requests.load(Ordering::Acquire);
        let req_succ = self.successful_requests.load(Ordering::Acquire);
        let req_fail = self.failed_requests.load(Ordering::Acquire);
        let hits = self.cache_hits.load(Ordering::Acquire);
        let misses = self.cache_misses.load(Ordering::Acquire);
        let total_time = self.cumulative_latency_us.load(Ordering::Acquire);
        
        let avg_latency = if req_total > 0 {
            total_time as f64 / req_total as f64
        } else {
            0.0
        };

        let uptime = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() - self.start_time;

        format!(
            "# HELP engine_uptime_seconds The total time the engine has been running.\n\
             # TYPE engine_uptime_seconds gauge\n\
             engine_uptime_seconds {}\n\n\
             # HELP engine_http_requests_total The total number of HTTP requests processed.\n\
             # TYPE engine_http_requests_total counter\n\
             engine_http_requests_total {{status=\"200\"}} {}\n\
             engine_http_requests_total {{status=\"4xx\"}} {}\n\n\
             # HELP engine_cache_events_total The number of LRU cache hits and misses.\n\
             # TYPE engine_cache_events_total counter\n\
             engine_cache_events_total {{type=\"hit\"}} {}\n\
             engine_cache_events_total {{type=\"miss\"}} {}\n\n\
             # HELP engine_latency_microseconds Average latency per request.\n\
             # TYPE engine_latency_microseconds gauge\n\
             engine_latency_microseconds {:.2}\n",
            uptime, req_succ, req_fail, hits, misses, avg_latency
        )
    }
}