/// 知识库文档的根节点
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub blocks: Vec<Block>,
}

/// 块级元素：构成文档骨架的基本单元
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// 标题级别 (1-6) 及内联内容
    Heading(usize, Vec<Inline>),
    /// 普通段落
    Paragraph(Vec<Inline>),
    /// 代码块，包含可选的语言类型和纯文本代码
    CodeBlock { language: String, code: String },
    /// 引用块，可嵌套其他块级元素
    BlockQuote(Vec<Block>),
    /// 列表，包含多个列表项及是否有序的标志 (true 为有序)
    List(Vec<ListItem>, bool),
    /// 水平分割线
    HorizontalRule,
}

/// 列表项实体，支持多段落嵌套
#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub blocks: Vec<Block>,
}

/// 内联元素：构成段落内部文本格式的最小单元
#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    /// 纯文本
    Text(String),
    /// 加粗文本 **text**
    Bold(Vec<Inline>),
    /// 斜体文本 *text*
    Italic(Vec<Inline>),
    /// 行内代码 `code`
    CodeSpan(String),
    /// 标准超链接 [text](url)
    Link { text: String, url: String },
    /// 知识图谱专属双链 [[Concept]]
    KnowledgeLink(String),
}