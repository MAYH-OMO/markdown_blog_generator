//! 知识库底层 Markdown 解析引擎
//! 包含抽象语法树(AST)定义、词法分析与 HTML 渲染流水线

pub mod ast;
pub mod lexer;
pub mod html_emitter;

pub use lexer::MarkdownParser;
pub use html_emitter::HtmlEmitter;