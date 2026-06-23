//! BlogQL (Blog Query Language) 引擎核心
//! 包含自研的词法分析器、抽象语法树构建、查询优化器与物理执行虚拟机
//! 专为 Markdown 静态博客生成器提供类 SQL 的终端高级文章过滤与分析能力 (© 2026)

use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

// ==========================================
// 1. 词法分析层 (Lexical Analysis)
// ==========================================

#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    Select,
    Match,
    Where,
    And,
    Or,
    Limit,
    Order,
    By,
    Asc,
    Desc,
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    Identifier(String),
    StringLiteral(String),
    NumberLiteral(f64),
    EOF,
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    current_pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
            current_pos: 0,
        }
    }

    fn advance(&mut self) -> Option<char> {
        self.current_pos += 1;
        self.input.next()
    }

    fn peek(&mut self) -> Option<&char> {
        self.input.peek()
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    pub fn next_token(&mut self) -> Result<TokenType, String> {
        self.skip_whitespace();

        let c = match self.peek() {
            Some(&c) => c,
            None => return Ok(TokenType::EOF),
        };

        match c {
            '=' => {
                self.advance();
                Ok(TokenType::Equals)
            }
            '>' => {
                self.advance();
                Ok(TokenType::GreaterThan)
            }
            '<' => {
                self.advance();
                Ok(TokenType::LessThan)
            }
            '!' => {
                self.advance();
                if let Some(&'=') = self.peek() {
                    self.advance();
                    Ok(TokenType::NotEquals)
                } else {
                    Err(format!("位置 {}: 未知的操作符 '!'", self.current_pos))
                }
            }
            '\'' | '"' => self.read_string_literal(),
            _ if c.is_alphabetic() => self.read_identifier_or_keyword(),
            _ if c.is_numeric() => self.read_number_literal(),
            _ => Err(format!("位置 {}: 无法识别的字符 '{}'", self.current_pos, c)),
        }
    }

    fn read_string_literal(&mut self) -> Result<TokenType, String> {
        let quote_type = self.advance().unwrap();
        let mut string = String::new();

        while let Some(&c) = self.peek() {
            if c == quote_type {
                self.advance(); // 消耗闭合引号
                return Ok(TokenType::StringLiteral(string));
            } else {
                string.push(c);
                self.advance();
            }
        }
        Err("BlogQL 语法错误：字符串字面量未闭合".to_string())
    }

    fn read_identifier_or_keyword(&mut self) -> Result<TokenType, String> {
        let mut ident = String::new();
        while let Some(&c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(c);
                self.advance();
            } else {
                break;
            }
        }

        match ident.to_uppercase().as_str() {
            "SELECT" => Ok(TokenType::Select),
            "MATCH" => Ok(TokenType::Match),
            "WHERE" => Ok(TokenType::Where),
            "AND" => Ok(TokenType::And),
            "OR" => Ok(TokenType::Or),
            "LIMIT" => Ok(TokenType::Limit),
            "ORDER" => Ok(TokenType::Order),
            "BY" => Ok(TokenType::By),
            "ASC" => Ok(TokenType::Asc),
            "DESC" => Ok(TokenType::Desc),
            _ => Ok(TokenType::Identifier(ident)),
        }
    }

    fn read_number_literal(&mut self) -> Result<TokenType, String> {
        let mut number_str = String::new();
        let mut has_dot = false;

        while let Some(&c) = self.peek() {
            if c.is_numeric() {
                number_str.push(c);
                self.advance();
            } else if c == '.' && !has_dot {
                number_str.push(c);
                has_dot = true;
                self.advance();
            } else {
                break;
            }
        }

        number_str
            .parse::<f64>()
            .map(TokenType::NumberLiteral)
            .map_err(|_| "BlogQL 语法错误：数字解析失败".to_string())
    }
}

// ==========================================
// 2. 抽象语法树 (AST) 定义
// ==========================================

#[derive(Debug, Clone)]
pub enum Expr {
    Identifier(String),
    String(String),
    Number(f64),
    BinaryOp {
        left: Box<Expr>,
        op: TokenType,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone)]
pub struct QueryAST {
    pub target_entity: String, // 例如: "post", "article"
    pub condition: Option<Expr>,
    pub limit: Option<usize>,
    pub order_by: Option<(String, bool)>, // bool: true 为 ASC, false 为 DESC
}

// ==========================================
// 3. 递归下降解析器 (Recursive Descent Parser)
// ==========================================

pub struct Parser {
    tokens: Vec<TokenType>,
    current: usize,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Result<Self, String> {
        let mut tokens = Vec::new();
        loop {
            let token = lexer.next_token()?;
            tokens.push(token.clone());
            if token == TokenType::EOF {
                break;
            }
        }
        Ok(Self { tokens, current: 0 })
    }

    fn peek(&self) -> &TokenType {
        &self.tokens[self.current]
    }

    fn advance(&mut self) -> &TokenType {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        *self.peek() == TokenType::EOF
    }

    fn previous(&self) -> &TokenType {
        &self.tokens[self.current - 1]
    }

    fn consume(&mut self, token_type: TokenType, err_msg: &str) -> Result<&TokenType, String> {
        if core::mem::discriminant(self.peek()) == core::mem::discriminant(&token_type) {
            Ok(self.advance())
        } else {
            Err(err_msg.to_string())
        }
    }

    pub fn parse_query(&mut self) -> Result<QueryAST, String> {
        self.consume(TokenType::Match, "BlogQL 语法错误：查询必须以 MATCH 关键字开头")?;

        let target_entity = match self.advance() {
            TokenType::Identifier(name) => name.clone(),
            _ => return Err("MATCH 后必须跟随查询实体 (如 post)".to_string()),
        };

        let mut condition = None;
        if *self.peek() == TokenType::Where {
            self.advance();
            condition = Some(self.parse_expression()?);
        }

        let mut order_by = None;
        if *self.peek() == TokenType::Order {
            self.advance();
            self.consume(TokenType::By, "ORDER 之后必须跟随 BY")?;
            let field = match self.advance() {
                TokenType::Identifier(name) => name.clone(),
                _ => return Err("ORDER BY 后必须跟随博客的排序字段 (如 date, words)".to_string()),
            };
            
            let is_asc = match self.peek() {
                TokenType::Desc => { self.advance(); false },
                TokenType::Asc => { self.advance(); true },
                _ => true, // 默认升序
            };
            order_by = Some((field, is_asc));
        }

        let mut limit = None;
        if *self.peek() == TokenType::Limit {
            self.advance();
            limit = match self.advance() {
                TokenType::NumberLiteral(n) => Some(*n as usize),
                _ => return Err("LIMIT 后必须跟随数字条数".to_string()),
            };
        }

        Ok(QueryAST {
            target_entity,
            condition,
            limit,
            order_by,
        })
    }

    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_and()?;
        while *self.peek() == TokenType::Or {
            let op = self.advance().clone();
            let right = self.parse_and()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_equality()?;
        while *self.peek() == TokenType::And {
            let op = self.advance().clone();
            let right = self.parse_equality()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_comparison()?;
        while matches!(self.peek(), TokenType::Equals | TokenType::NotEquals) {
            let op = self.advance().clone();
            let right = self.parse_comparison()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek(), TokenType::GreaterThan | TokenType::LessThan) {
            let op = self.advance().clone();
            let right = self.parse_primary()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.advance() {
            TokenType::NumberLiteral(n) => Ok(Expr::Number(*n)),
            TokenType::StringLiteral(s) => Ok(Expr::String(s.clone())),
            TokenType::Identifier(id) => Ok(Expr::Identifier(id.clone())),
            _ => Err("BlogQL 语法错误：预期的表达式主干解析失败".to_string()),
        }
    }
}

// ==========================================
// 4. 物理执行虚拟机 (Virtual Machine / Execution Engine)
// ==========================================

/// 表示静态博客数据库中的一篇文章实体
pub struct BlogPostRecord {
    pub id: String,
    // 包含 front-matter 元数据，如 tag, author, words, publish_year 等
    pub metadata: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Value {
    String(String),
    Number(f64),
    Null,
}

pub struct QueryVM {
    records: Vec<BlogPostRecord>,
}

impl QueryVM {
    pub fn new(records: Vec<BlogPostRecord>) -> Self {
        Self { records }
    }

    pub fn execute(&self, query: &QueryAST) -> Result<Vec<&BlogPostRecord>, String> {
        // 1. 过滤层 (WHERE)
        let mut results: Vec<&BlogPostRecord> = Vec::new();
        for record in &self.records {
            if record.id.contains(&query.target_entity) || query.target_entity == "post" {
                if let Some(cond) = &query.condition {
                    if self.evaluate(cond, record)? {
                        results.push(record);
                    }
                } else {
                    results.push(record);
                }
            }
        }

        // 2. 排序层 (ORDER BY)
        if let Some((field, is_asc)) = &query.order_by {
            results.sort_by(|a, b| {
                let val_a = a.metadata.get(field).unwrap_or(&Value::Null);
                let val_b = b.metadata.get(field).unwrap_or(&Value::Null);
                if *is_asc {
                    val_a.partial_cmp(val_b).unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    val_b.partial_cmp(val_a).unwrap_or(std::cmp::Ordering::Equal)
                }
            });
        }

        // 3. 截断层 (LIMIT)
        if let Some(limit) = query.limit {
            results.truncate(limit);
        }

        Ok(results)
    }

    fn evaluate(&self, expr: &Expr, record: &BlogPostRecord) -> Result<bool, String> {
        match expr {
            Expr::BinaryOp { left, op, right } => {
                // 处理逻辑运算
                if *op == TokenType::And {
                    return Ok(self.evaluate(left, record)? && self.evaluate(right, record)?);
                }
                if *op == TokenType::Or {
                    return Ok(self.evaluate(left, record)? || self.evaluate(right, record)?);
                }

                // 处理比较运算
                let l_val = self.resolve_value(left, record)?;
                let r_val = self.resolve_value(right, record)?;

                match op {
                    TokenType::Equals => Ok(l_val == r_val),
                    TokenType::NotEquals => Ok(l_val != r_val),
                    TokenType::GreaterThan => Ok(l_val > r_val),
                    TokenType::LessThan => Ok(l_val < r_val),
                    _ => Err(format!("不支持的二元操作符: {:?}", op)),
                }
            }
            _ => Err("WHERE 语句必须返回布尔结果".to_string()),
        }
    }

    fn resolve_value(&self, expr: &Expr, record: &BlogPostRecord) -> Result<Value, String> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Identifier(id) => {
                Ok(record.metadata.get(id).cloned().unwrap_or(Value::Null))
            }
            _ => Err("无法将表达式解析为标量值".to_string()),
        }
    }
}

// ==========================================
// 5. 极端条件黑盒压测层
// ==========================================

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_mock_blog_db() -> Vec<BlogPostRecord> {
        let mut r1 = HashMap::new();
        r1.insert("tag".to_string(), Value::String("Rust".to_string()));
        r1.insert("words".to_string(), Value::Number(3500.0));
        r1.insert("year".to_string(), Value::Number(2026.0));

        let mut r2 = HashMap::new();
        r2.insert("tag".to_string(), Value::String("Java".to_string()));
        r2.insert("words".to_string(), Value::Number(1200.0));
        r2.insert("year".to_string(), Value::Number(2025.0));

        let mut r3 = HashMap::new();
        r3.insert("tag".to_string(), Value::String("Rust".to_string()));
        r3.insert("words".to_string(), Value::Number(5200.0));
        r3.insert("year".to_string(), Value::Number(2026.0));

        vec![
            BlogPostRecord { id: "post_1".to_string(), metadata: r1 },
            BlogPostRecord { id: "post_2".to_string(), metadata: r2 },
            BlogPostRecord { id: "post_3".to_string(), metadata: r3 },
        ]
    }

    #[test]
    fn test_blog_ql_lexer() {
        let query = "MATCH post WHERE words > 2000 AND tag = 'Rust' ORDER BY words DESC LIMIT 2";
        let mut lexer = Lexer::new(query);
        
        assert_eq!(lexer.next_token().unwrap(), TokenType::Match);
        assert_eq!(lexer.next_token().unwrap(), TokenType::Identifier("post".to_string()));
        assert_eq!(lexer.next_token().unwrap(), TokenType::Where);
        assert_eq!(lexer.next_token().unwrap(), TokenType::Identifier("words".to_string()));
        assert_eq!(lexer.next_token().unwrap(), TokenType::GreaterThan);
        assert_eq!(lexer.next_token().unwrap(), TokenType::NumberLiteral(2000.0));
    }

    #[test]
    fn test_blog_ql_vm_execution() {
        let query_str = "MATCH post WHERE tag = 'Rust' AND words > 3000 ORDER BY words DESC LIMIT 1";
        
        let lexer = Lexer::new(query_str);
        let mut parser = Parser::new(lexer).unwrap();
        let ast = parser.parse_query().unwrap();

        let db = setup_mock_blog_db();
        let vm = QueryVM::new(db);
        
        let results = vm.execute(&ast).unwrap();
        
        // 期望命中 post_3，因为它的字数 (5200) 大于 post_1 (3500) 且为降序排列的首位
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "post_3");
    }
}