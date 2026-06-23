//! 高级查询语法解析器
//! 用于将终端输入的字符串编译为布尔查询抽象语法树 (AST)

use std::iter::Peekable;
use std::str::Chars;

/// 查询语句的最小词法单元
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    And,
    Or,
    Not,
    LParen,
    RParen,
    Word(String),
}

/// 查询条件的抽象语法树节点
#[derive(Debug, PartialEq, Clone)]
pub enum QueryExpr {
    Term(String),
    And(Box<QueryExpr>, Box<QueryExpr>),
    Or(Box<QueryExpr>, Box<QueryExpr>),
    Not(Box<QueryExpr>),
}

/// 词法分析器：将纯文本流转化为 Token 流
pub struct QueryLexer<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> QueryLexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().peekable(),
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        while let Some(&c) = self.chars.peek() {
            match c {
                ' ' | '\t' | '\n' | '\r' => {
                    self.chars.next(); // 忽略空白符
                }
                '(' => {
                    tokens.push(Token::LParen);
                    self.chars.next();
                }
                ')' => {
                    tokens.push(Token::RParen);
                    self.chars.next();
                }
                _ if c.is_alphanumeric() => {
                    let word = self.consume_word();
                    let token = match word.to_uppercase().as_str() {
                        "AND" => Token::And,
                        "OR" => Token::Or,
                        "NOT" => Token::Not,
                        _ => Token::Word(word.to_lowercase()),
                    };
                    tokens.push(token);
                }
                _ => return Err(format!("无法识别的查询字符: {}", c)),
            }
        }
        Ok(tokens)
    }

    fn consume_word(&mut self) -> String {
        let mut word = String::new();
        while let Some(&c) = self.chars.peek() {
            if c.is_alphanumeric() {
                word.push(c);
                self.chars.next();
            } else {
                break;
            }
        }
        word
    }
}

/// 递归下降解析器：将 Token 流编译为 AST
pub struct QueryParser {
    tokens: Vec<Token>,
    pos: usize,
}

impl QueryParser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<QueryExpr, String> {
        if self.tokens.is_empty() {
            return Err("查询语句为空".to_string());
        }
        let expr = self.parse_or()?;
        if self.pos < self.tokens.len() {
            return Err("查询语法错误：存在未预期的尾随符号".to_string());
        }
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<QueryExpr, String> {
        let mut left = self.parse_and()?;
        while self.match_token(Token::Or) {
            let right = self.parse_and()?;
            left = QueryExpr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<QueryExpr, String> {
        let mut left = self.parse_not()?;
        while self.match_token(Token::And) {
            let right = self.parse_not()?;
            left = QueryExpr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<QueryExpr, String> {
        if self.match_token(Token::Not) {
            let expr = self.parse_primary()?;
            Ok(QueryExpr::Not(Box::new(expr)))
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<QueryExpr, String> {
        if self.match_token(Token::LParen) {
            let expr = self.parse_or()?;
            if !self.match_token(Token::RParen) {
                return Err("括号不匹配：缺少右括号 ')'".to_string());
            }
            Ok(expr)
        } else if self.pos < self.tokens.len() {
            // 安全写法：直接通过索引判断，不持有 self 的引用
            if let Token::Word(w) = &self.tokens[self.pos] {
                let term = w.clone(); // 把数据克隆出来
                self.pos += 1;        // 现在可以安全地修改 self 了！
                Ok(QueryExpr::Term(term))
            } else {
                Err("查询语法错误：期望关键字或括号".to_string())
            }
        } else {
            Err("查询语法错误：意外的结尾".to_string())
        }
    }

    fn match_token(&mut self, expected: Token) -> bool {
        if self.pos < self.tokens.len() && self.tokens[self.pos] == expected {
            self.pos += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complex_query_parsing() {
        let query = "(rust AND safe) OR NOT memory";
        let mut lexer = QueryLexer::new(query);
        let tokens = lexer.tokenize().unwrap();
        
        let mut parser = QueryParser::new(tokens);
        let ast = parser.parse().unwrap();
        
        match ast {
            QueryExpr::Or(left, right) => {
                assert!(matches!(*right, QueryExpr::Not(_)));
                if let QueryExpr::And(l_term, r_term) = *left {
                    assert_eq!(*l_term, QueryExpr::Term("rust".into()));
                    assert_eq!(*r_term, QueryExpr::Term("safe".into()));
                } else {
                    panic!("左子树解析失败");
                }
            }
            _ => panic!("根节点解析失败"),
        }
    }
}