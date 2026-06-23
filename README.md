# 🚀 PureRust-BlogEngine (纯 Rust 静态博客生成与检索引擎)
Rust: 1.70+ | Code Size: 4000+ Lines | Dependencies: Zero Core | License: MIT

一个完全由纯 Rust 手工打造的工业级、高性能 Markdown 静态博客系统。
本项目未依赖任何外部核心框架，从底层重新实现了 AST 抽象语法树编译、MPSC 并发网络栈、B+ 树倒排索引以及 LRU 缓存调度，为极客提供秒级构建与极速检索体验。

# ✨ 核心架构与技术特性
本项目由四大核心子系统构成，深度融合了多种高级数据结构与图论/NLP算法：

## 1. 🛠️ 编译与渲染流水线 (Compiler & Renderer)
自研 Markdown AST 解析器：实现从纯文本到抽象语法树的词法/语法分析，并集成 HTML 发射器。

动态模板虚拟机 (Template Engine)：支持变量注入、条件分支 (if/else) 和迭代循环 (for) 的页面渲染。

零依赖 CLI 解析：状态机驱动的命令行工具，支持 build、serve、search 路由分发。

## 2. 🗄️ 高性能存储与检索 (Storage & Search)
B+ 树倒排索引：基于 Arena 分配器构建纯内存 B+ 树，实现博客内容的秒级挂载。

TF-IDF 检索引擎：内置轻量级搜索引擎，利用 TF-IDF 算法为布尔检索结果进行相关性权重打分与降序排列。

布隆过滤器 (Bloom Filter)：在索引层前置拦截无效查询，极大降低无意义的检索开销。

## 3. 🌐 并发网络与缓存中间件 (Network & Cache)
原生 TCP 引擎：基于 MPSC 通道与线程池构建的底层 HTTP/1.1 服务器。

LRU 页面缓存调度器：由 RwLock 读写锁驱动，将高并发下的磁盘 I/O 命中率提升至极速内存响应（平均耗时降低近 800%）。

Prometheus 级系统探针：内置 Telemetry 监控接口 (/metrics)，实时上报 Uptime、缓存穿透率及平均微秒级延迟。

## 4. 🧠 智能分析与诊断 (Smart Analytics)
Tarjan 拓扑闭环分析：利用 Tarjan 算法分析博客双链结构，检测文章间的循环引用与孤岛节点。

NLP 拼写检查系统：结合编辑距离 (Levenshtein Distance) 与 BK-树，对文章中的拼写错误进行语义检测。

BlogQL 查询虚拟机：自研轻量级数据查询语法，支持动态提取文章元数据。

# 🚀 快速开始
环境要求
Rust 1.70 或更高版本

Git

## 1. 克隆与目录准备
由于项目默认的数据源目录为 content，输出目录为 public，请在运行前按如下结构准备测试文件：

git clone <your_repo_url> markdown_blog_generator

cd markdown_blog_generator

mkdir content

echo "# 欢迎使用博客引擎\n内置 LRU 缓存 与 TF-IDF 搜索！" > content/hello.md

## 2. 编译并生成博客 (Build)
将 content 目录下的 Markdown 文件转换为 HTML，并触发底层的 Tarjan 图谱检测和 BK-Tree 拼写检查。

cargo run -- build
(编译成功后，生成的静态页面将输出至 public 目录)

## 3. 启动高并发预览服务 (Serve)
启动附带 LRU 热点缓存和 Prometheus 监控探针的并发服务器。

cargo run -- serve

页面访问：打开浏览器访问 [http://127.0.0.1:8080/hello.html](http://127.0.0.1:8080/hello.html) (多次刷新即可在终端观察到 [HIT] 缓存命中极速响应日志)。

探针监控面板：访问 [http://127.0.0.1:8080/metrics](http://127.0.0.1:8080/metrics) 查看系统级实时指标。

## 4. 终端倒排全文检索 (Search)
依托于 B+ 树与 TF-IDF 算法，在终端极速查找文章内容。

cargo run -- search "缓存"
(💡 中文分词提示：受限于纯 Rust 原生实现原则，系统采用空格分词逻辑。针对中文内容搜索，请确保 Markdown 源文件中的关键词前后存在空格)

# 📂 项目结构说明
Cargo.toml：依赖与项目配置

src/cli/：命令行状态机解析器

src/compiler/：AST 解析与 HTML 发射器

src/template/：动态模板引擎与虚拟机

src/storage/：B+树、倒排索引、TF-IDF与布隆过滤器

src/server/：多线程 TCP 引擎与 LRU 缓存读写锁调度

src/analytics/：Tarjan 算法、BK-Tree 拼写检查与 BlogQL

src/main.rs：程序入口与生命周期管理

content/：默认 Markdown 源文件夹 (用户创建)

public/：默认 HTML 输出文件夹 (系统生成)

tests/：单元测试与黑盒集成测试


# 👥 团队协作与分工 
本项目严格基于 Git 协作开发，共计 4000+ 行代码，团队分工如下：

马宇涵 (组长)：负责系统整体架构设计、底层数据结构构建（B+树、倒排索引）、核心算法实现（Tarjan、BK-Tree、TF-IDF）及编译渲染流水线。

解开航 (组员)：负责网络层构建（MPSC 并发调度池、纯手写 TCP/HTTP 协议解析器）以及系统监控探针 (Telemetry) 的埋点开发。

管庆雨 (组员)：负责构建零依赖 CLI 命令行解析器、文件 I/O 调度系统，以及基于 RwLock 驱动的 LRU 页面热点缓存中间件。

# 📄 许可证
本项目采用 MIT License 开源许可。
