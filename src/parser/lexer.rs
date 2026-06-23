use super::ast::*;

/// 手写递归下降解析器，用于将纯文本转化为 AST
pub struct MarkdownParser<'a> {
    input: &'a str,
}

impl<'a> MarkdownParser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input }
    }

    /// 执行全量解析，返回 AST 根节点
    pub fn parse(&self) -> Document {
        let lines: Vec<&str> = self.input.lines().collect();
        let mut blocks = Vec::new();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i];
            if line.trim().is_empty() {
                i += 1;
                continue;
            }

            // 解析代码块
            if line.starts_with("```") {
                let language = line.trim_start_matches("```").trim().to_string();
                let mut code_content = String::new();
                i += 1;
                while i < lines.len() && !lines[i].starts_with("```") {
                    code_content.push_str(lines[i]);
                    code_content.push('\n');
                    i += 1;
                }
                blocks.push(Block::CodeBlock {
                    language,
                    code: code_content,
                });
                i += 1;
                continue;
            }

            // 解析标题
            if line.starts_with('#') {
                let mut level = 0;
                for c in line.chars() {
                    if c == '#' {
                        level += 1;
                    } else {
                        break;
                    }
                }
                if level > 0 && level <= 6 && line[level..].starts_with(' ') {
                    let content = line[level + 1..].trim();
                    blocks.push(Block::Heading(level, self.parse_inline(content)));
                    i += 1;
                    continue;
                }
            }

            // 解析水平分割线
            if line.trim() == "---" || line.trim() == "***" {
                blocks.push(Block::HorizontalRule);
                i += 1;
                continue;
            }

            // 解析引用块
            if line.starts_with('>') {
                let mut quote_content = String::new();
                while i < lines.len() && lines[i].starts_with('>') {
                    quote_content.push_str(lines[i].trim_start_matches('>').trim());
                    quote_content.push('\n');
                    i += 1;
                }
                // 递归解析引用块内部
                let sub_parser = MarkdownParser::new(&quote_content);
                blocks.push(Block::BlockQuote(sub_parser.parse().blocks));
                continue;
            }

            // 默认解析为段落
            let mut paragraph = String::from(line);
            i += 1;
            while i < lines.len() && !lines[i].trim().is_empty() && !self.is_block_start(lines[i]) {
                paragraph.push(' ');
                paragraph.push_str(lines[i].trim());
                i += 1;
            }
            blocks.push(Block::Paragraph(self.parse_inline(&paragraph)));
        }

        Document { blocks }
    }

    /// 判断是否遇到了新的块级元素起点
    fn is_block_start(&self, line: &str) -> bool {
        line.starts_with('#')
            || line.starts_with("```")
            || line.starts_with('>')
            || line.trim() == "---"
    }

    /// 核心内联解析引擎：利用游标扫描粗体、斜体、链接及知识节点
    fn parse_inline(&self, text: &str) -> Vec<Inline> {
        let mut inlines = Vec::new();
        let mut chars = text.chars().peekable();
        let mut current_text = String::new();

        while let Some(c) = chars.next() {
            match c {
                // 处理粗体和斜体
                '*' => {
                    if chars.peek() == Some(&'*') {
                        chars.next(); // 消耗第二个 *
                        Self::flush_text(&mut current_text, &mut inlines);
                        let mut inner = String::new();
                        while let Some(ic) = chars.next() {
                            if ic == '*' && chars.peek() == Some(&'*') {
                                chars.next(); // 结束符
                                break;
                            }
                            inner.push(ic);
                        }
                        inlines.push(Inline::Bold(self.parse_inline(&inner)));
                    } else {
                        Self::flush_text(&mut current_text, &mut inlines);
                        let mut inner = String::new();
                        while let Some(ic) = chars.next() {
                            if ic == '*' { break; }
                            inner.push(ic);
                        }
                        inlines.push(Inline::Italic(self.parse_inline(&inner)));
                    }
                }
                // 处理行内代码
                '`' => {
                    Self::flush_text(&mut current_text, &mut inlines);
                    let mut code = String::new();
                    while let Some(ic) = chars.next() {
                        if ic == '`' { break; }
                        code.push(ic);
                    }
                    inlines.push(Inline::CodeSpan(code));
                }
                // 处理知识图谱链接 [[Node]] 和普通链接 [Text](Url)
                '[' => {
                    Self::flush_text(&mut current_text, &mut inlines);
                    if chars.peek() == Some(&'[') {
                        chars.next(); // 消耗第二个 [
                        let mut node_name = String::new();
                        while let Some(ic) = chars.next() {
                            if ic == ']' && chars.peek() == Some(&']') {
                                chars.next();
                                break;
                            }
                            node_name.push(ic);
                        }
                        inlines.push(Inline::KnowledgeLink(node_name));
                    } else {
                        let mut link_text = String::new();
                        while let Some(ic) = chars.next() {
                            if ic == ']' { break; }
                            link_text.push(ic);
                        }
                        if chars.peek() == Some(&'(') {
                            chars.next(); // 消耗 (
                            let mut url = String::new();
                            while let Some(ic) = chars.next() {
                                if ic == ')' { break; }
                                url.push(ic);
                            }
                            inlines.push(Inline::Link { text: link_text, url });
                        } else {
                            // 不是标准链接，回退为普通文本
                            current_text.push('[');
                            current_text.push_str(&link_text);
                            current_text.push(']');
                        }
                    }
                }
                _ => current_text.push(c),
            }
        }
        Self::flush_text(&mut current_text, &mut inlines);
        inlines
    }

    fn flush_text(current: &mut String, inlines: &mut Vec<Inline>) {
        if !current.is_empty() {
            inlines.push(Inline::Text(current.clone()));
            current.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_parsing() {
        let parser = MarkdownParser::new("## Core Engine Architecture");
        let doc = parser.parse();
        assert_eq!(
            doc.blocks[0],
            Block::Heading(2, vec![Inline::Text("Core Engine Architecture".into())])
        );
    }

    #[test]
    fn test_knowledge_link_parsing() {
        let parser = MarkdownParser::new("Analyze [[B+ Tree]] implementation.");
        let doc = parser.parse();
        if let Block::Paragraph(inlines) = &doc.blocks[0] {
            assert_eq!(inlines[1], Inline::KnowledgeLink("B+ Tree".into()));
        } else {
            panic!("Expected paragraph");
        }
    }
    
    #[test]
    fn test_code_block() {
        let md = "```rust\nfn main() {}\n```";
        let parser = MarkdownParser::new(md);
        let doc = parser.parse();
        if let Block::CodeBlock { language, code } = &doc.blocks[0] {
            assert_eq!(language, "rust");
            assert_eq!(code, "fn main() {}\n");
        } else {
            panic!("Expected Code Block");
        }
    }
}