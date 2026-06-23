use super::ast::*;

/// 负责将内存中的 AST 结构序列化为目标 HTML 字符串
pub struct HtmlEmitter;

impl HtmlEmitter {
    /// 对外暴露的渲染入口
    pub fn emit_document(doc: &Document) -> String {
        let mut output = String::new();
        for block in &doc.blocks {
            output.push_str(&Self::emit_block(block));
            output.push('\n');
        }
        output
    }

    fn emit_block(block: &Block) -> String {
        match block {
            Block::Heading(level, inlines) => {
                let inner = Self::emit_inlines(inlines);
                // 自动生成锚点 ID 用于页内跳转
                let anchor = inner.to_lowercase().replace(' ', "-");
                format!("<h{} id=\"{}\">{}</h{}>", level, anchor, inner, level)
            }
            Block::Paragraph(inlines) => {
                format!("<p>{}</p>", Self::emit_inlines(inlines))
            }
            Block::CodeBlock { language, code } => {
                let escaped_code = code.replace('<', "&lt;").replace('>', "&gt;");
                format!("<pre><code class=\"language-{}\">{}</code></pre>", language, escaped_code)
            }
            Block::BlockQuote(blocks) => {
                let mut inner = String::new();
                for b in blocks {
                    inner.push_str(&Self::emit_block(b));
                }
                format!("<blockquote>{}</blockquote>", inner)
            }
            Block::HorizontalRule => "<hr />".to_string(),
            Block::List(_, _) => unimplemented!("Lists rendering mapped to advanced tree algorithms"),
        }
    }

    fn emit_inlines(inlines: &[Inline]) -> String {
        let mut output = String::new();
        for inline in inlines {
            match inline {
                Inline::Text(text) => output.push_str(text),
                Inline::Bold(inner) => output.push_str(&format!("<strong>{}</strong>", Self::emit_inlines(inner))),
                Inline::Italic(inner) => output.push_str(&format!("<em>{}</em>", Self::emit_inlines(inner))),
                Inline::CodeSpan(code) => output.push_str(&format!("<code>{}</code>", code)),
                Inline::Link { text, url } => {
                    output.push_str(&format!("<a href=\"{}\">{}</a>", url, text))
                }
                Inline::KnowledgeLink(node) => {
                    // 知识节点转化为带有特定 class 的超链接，供后续前端图谱关联使用
                    output.push_str(&format!(
                        "<a href=\"node_{}.html\" class=\"knowledge-node\" data-node=\"{}\">🍄 {}</a>",
                        node.to_lowercase().replace(' ', "_"),
                        node,
                        node
                    ))
                }
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_emission() {
        let inlines = vec![
            Inline::Text("Learn ".into()),
            Inline::KnowledgeLink("Rust".into()),
        ];
        let p = Block::Paragraph(inlines);
        let doc = Document { blocks: vec![p] };
        
        let html = HtmlEmitter::emit_document(&doc);
        assert!(html.contains("<p>Learn <a href=\"node_rust.html\" class=\"knowledge-node\" data-node=\"Rust\">🍄 Rust</a></p>"));
    }
}