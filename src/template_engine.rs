//! 静态博客高阶动态模板渲染引擎 (Template Engine)
//! 纯手写实现，提供类似 Liquid/Jinja 的语法支持
//! 支持变量替换 {{ var }}、条件分支 {% if cond %} 与循环迭代 {% for item in iter %}

use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

// ==========================================
// 1. 动态类型上下文 (Context)
// ==========================================

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Number(f64),
    Boolean(bool),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
    Null,
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Boolean(b) => *b,
            Value::String(s) => !s.is_empty(),
            Value::Number(n) => *n != 0.0,
            Value::Array(a) => !a.is_empty(),
            Value::Object(_) => true,
            Value::Null => false,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::Array(_) => "[Array]".to_string(),
            Value::Object(_) => "[Object]".to_string(),
            Value::Null => "".to_string(),
        }
    }
}

pub struct RenderContext {
    data: HashMap<String, Value>,
}

impl RenderContext {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn insert(&mut self, key: &str, value: Value) {
        self.data.insert(key.to_string(), value);
    }

    /// 支持类似 "post.author.name" 的深层路径解析
    pub fn resolve_path(&self, path: &str) -> Value {
        let parts: Vec<&str> = path.split('.').collect();
        if parts.is_empty() {
            return Value::Null;
        }

        let mut current = self.data.get(parts[0]);
        for &part in parts.iter().skip(1) {
            match current {
                Some(Value::Object(map)) => current = map.get(part),
                _ => return Value::Null,
            }
        }

        current.cloned().unwrap_or(Value::Null)
    }
}

// ==========================================
// 2. 词法分析器 (Lexer)
// ==========================================

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    RawText(String),
    Variable(String),
    IfOpen(String),
    Else,
    IfClose,
    ForOpen { item: String, collection: String },
    ForClose,
    EOF,
}

pub struct TemplateLexer<'a> {
    input: Peekable<Chars<'a>>,
    buffer: String,
}

impl<'a> TemplateLexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
            buffer: String::new(),
        }
    }

    fn advance(&mut self) -> Option<char> {
        self.input.next()
    }

    fn peek(&mut self) -> Option<&char> {
        self.input.peek()
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(&c) = self.peek() {
            if c == '{' {
                self.advance();
                if let Some(&next_c) = self.peek() {
                    if next_c == '{' {
                        // 解析变量 {{ ... }}
                        if !self.buffer.is_empty() {
                            tokens.push(Token::RawText(self.buffer.clone()));
                            self.buffer.clear();
                        }
                        self.advance();
                        tokens.push(self.parse_variable_tag()?);
                        continue;
                    } else if next_c == '%' {
                        // 解析控制块 {% ... %}
                        if !self.buffer.is_empty() {
                            tokens.push(Token::RawText(self.buffer.clone()));
                            self.buffer.clear();
                        }
                        self.advance();
                        tokens.push(self.parse_control_tag()?);
                        continue;
                    }
                }
                self.buffer.push('{');
            } else {
                self.buffer.push(c);
                self.advance();
            }
        }

        if !self.buffer.is_empty() {
            tokens.push(Token::RawText(self.buffer.clone()));
        }
        tokens.push(Token::EOF);

        Ok(tokens)
    }

    fn parse_variable_tag(&mut self) -> Result<Token, String> {
        let mut content = String::new();
        while let Some(c) = self.advance() {
            if c == '}' && self.peek() == Some(&'}') {
                self.advance(); // 消耗第二个 }
                return Ok(Token::Variable(content.trim().to_string()));
            }
            content.push(c);
        }
        Err("变量标签未闭合".to_string())
    }

    fn parse_control_tag(&mut self) -> Result<Token, String> {
        let mut content = String::new();
        while let Some(c) = self.advance() {
            if c == '%' && self.peek() == Some(&'}') {
                self.advance(); // 消耗 }
                let content = content.trim();
                return self.evaluate_control_content(content);
            }
            content.push(c);
        }
        Err("控制标签未闭合".to_string())
    }

    fn evaluate_control_content(&self, content: &str) -> Result<Token, String> {
        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.is_empty() {
            return Err("空的控制标签".to_string());
        }

        match parts[0] {
            "if" => {
                if parts.len() == 2 {
                    Ok(Token::IfOpen(parts[1].to_string()))
                } else {
                    Err("无效的 if 语法".to_string())
                }
            }
            "else" => Ok(Token::Else),
            "endif" => Ok(Token::IfClose),
            "for" => {
                if parts.len() == 4 && parts[2] == "in" {
                    Ok(Token::ForOpen {
                        item: parts[1].to_string(),
                        collection: parts[3].to_string(),
                    })
                } else {
                    Err("无效的 for 语法，期望格式: for item in collection".to_string())
                }
            }
            "endfor" => Ok(Token::ForClose),
            _ => Err(format!("未知的控制指令: {}", parts[0])),
        }
    }
}

// ==========================================
// 3. 抽象语法树 (AST)
// ==========================================

#[derive(Debug, Clone)]
pub enum TemplateNode {
    Text(String),
    Variable(String),
    IfBlock {
        condition: String,
        true_branch: Vec<TemplateNode>,
        false_branch: Option<Vec<TemplateNode>>,
    },
    ForBlock {
        item_name: String,
        collection_path: String,
        body: Vec<TemplateNode>,
    },
}

// ==========================================
// 4. 递归下降解析器 (Parser)
// ==========================================

pub struct TemplateParser {
    tokens: Vec<Token>,
    pos: usize,
}

impl TemplateParser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<TemplateNode>, String> {
        self.parse_sequence(Token::EOF)
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::EOF)
    }

    fn advance(&mut self) -> &Token {
        let token = &self.tokens[self.pos];
        self.pos += 1;
        token
    }

    fn parse_sequence(&mut self, stop_token: Token) -> Result<Vec<TemplateNode>, String> {
        let mut nodes = Vec::new();

        while self.peek() != &Token::EOF && self.peek() != &stop_token {
            let token = self.advance().clone();
            match token {
                Token::RawText(text) => nodes.push(TemplateNode::Text(text)),
                Token::Variable(var) => nodes.push(TemplateNode::Variable(var)),
                Token::IfOpen(cond) => {
                    let mut true_branch = Vec::new();
                    let mut false_branch = None;

                    // 解析真值分支
                    while self.peek() != &Token::IfClose && self.peek() != &Token::Else && self.peek() != &Token::EOF {
                        true_branch.extend(self.parse_sequence(Token::Else)?); // 暂时截断到 Else
                    }

                    if self.peek() == &Token::Else {
                        self.advance(); // 消耗 else
                        false_branch = Some(self.parse_sequence(Token::IfClose)?);
                    }

                    if self.peek() == &Token::IfClose {
                        self.advance(); // 消耗 endif
                    } else {
                        return Err("缺少 endif 闭合标签".to_string());
                    }

                    nodes.push(TemplateNode::IfBlock {
                        condition: cond,
                        true_branch,
                        false_branch,
                    });
                }
                Token::ForOpen { item, collection } => {
                    let body = self.parse_sequence(Token::ForClose)?;
                    if self.peek() == &Token::ForClose {
                        self.advance();
                    } else {
                        return Err("缺少 endfor 闭合标签".to_string());
                    }

                    nodes.push(TemplateNode::ForBlock {
                        item_name: item,
                        collection_path: collection,
                        body,
                    });
                }
                _ => return Err(format!("非法的标签序列: {:?}", token)),
            }
        }

        Ok(nodes)
    }
}

// ==========================================
// 5. 模板执行虚拟机 (Renderer)
// ==========================================

pub struct TemplateRenderer;

impl TemplateRenderer {
    pub fn render(nodes: &[TemplateNode], context: &RenderContext) -> Result<String, String> {
        let mut output = String::new();

        for node in nodes {
            match node {
                TemplateNode::Text(text) => output.push_str(text),
                TemplateNode::Variable(path) => {
                    let val = context.resolve_path(path);
                    output.push_str(&val.to_string());
                }
                TemplateNode::IfBlock { condition, true_branch, false_branch } => {
                    let val = context.resolve_path(condition);
                    if val.is_truthy() {
                        output.push_str(&Self::render(true_branch, context)?);
                    } else if let Some(fb) = false_branch {
                        output.push_str(&Self::render(fb, context)?);
                    }
                }
                TemplateNode::ForBlock { item_name, collection_path, body } => {
                    let collection_val = context.resolve_path(collection_path);
                    if let Value::Array(items) = collection_val {
                        for item in items {
                            // 为循环创建一个子作用域上下文，防止变量污染
                            let mut child_context = RenderContext::new();
                            child_context.data = context.data.clone();
                            child_context.insert(item_name, item);
                            output.push_str(&Self::render(body, &child_context)?);
                        }
                    } else {
                        // 若集合无效则跳过迭代
                    }
                }
            }
        }

        Ok(output)
    }

    /// 快捷外层 API：一键完成 解析+编译+渲染
    pub fn render_template(template_str: &str, context: &RenderContext) -> Result<String, String> {
        let mut lexer = TemplateLexer::new(template_str);
        let tokens = lexer.tokenize()?;
        let mut parser = TemplateParser::new(tokens);
        let ast = parser.parse()?;
        Self::render(&ast, context)
    }
}

// ==========================================
// 6. 核心编译链路测试
// ==========================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_interpolation() {
        let mut ctx = RenderContext::new();
        ctx.insert("title", Value::String("Rust Blog".to_string()));
        
        let template = "<h1>{{ title }}</h1>";
        let result = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert_eq!(result, "<h1>Rust Blog</h1>");
    }

    #[test]
    fn test_deep_object_resolution() {
        let mut ctx = RenderContext::new();
        let mut author = HashMap::new();
        author.insert("name".to_string(), Value::String("Yuhan".to_string()));
        ctx.insert("post", Value::Object(author));

        let template = "Author: {{ post.name }}";
        let result = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert_eq!(result, "Author: Yuhan");
    }

    #[test]
    fn test_if_else_control_flow() {
        let mut ctx = RenderContext::new();
        ctx.insert("is_draft", Value::Boolean(true));
        
        let template = "{% if is_draft %} [DRAFT] {% else %} [PUBLISHED] {% endif %}";
        let result = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert_eq!(result.trim(), "[DRAFT]");

        ctx.insert("is_draft", Value::Boolean(false));
        let result2 = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert_eq!(result2.trim(), "[PUBLISHED]");
    }

    #[test]
    fn test_for_loop_iteration() {
        let mut ctx = RenderContext::new();
        let tags = vec![
            Value::String("Rust".to_string()),
            Value::String("Backend".to_string()),
        ];
        ctx.insert("tags", Value::Array(tags));

        let template = "<ul>{% for tag in tags %}<li>{{ tag }}</li>{% endfor %}</ul>";
        let result = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert_eq!(result, "<ul><li>Rust</li><li>Backend</li></ul>");
    }

    #[test]
    fn test_complex_nested_ast() {
        let mut ctx = RenderContext::new();
        ctx.insert("show_list", Value::Boolean(true));
        let items = vec![Value::Number(1.0), Value::Number(2.0)];
        ctx.insert("items", Value::Array(items));

        let template = r#"
            {% if show_list %}
                {% for i in items %}
                    <span>{{ i }}</span>
                {% endfor %}
            {% endif %}
        "#;
        
        let result = TemplateRenderer::render_template(template, &ctx).unwrap();
        assert!(result.contains("<span>1</span>"));
        assert!(result.contains("<span>2</span>"));
    }
}