use std::{iter::Peekable, str::Chars};

use crate::{Diagnostic, Pos, Token};

pub(crate) struct Scanner<'a> {
    source: &'a str,
    iter: Peekable<Chars<'a>>,
    tokens: Vec<Token<'a>>,
    errors: Vec<Diagnostic>,
    start: usize,
    current: usize,
    pos: Pos,
    start_pos: Pos,
}

impl<'a> Scanner<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Scanner {
            source: input,
            iter: input.chars().peekable(),
            tokens: Vec::new(),
            errors: Vec::new(),
            start: 0,
            current: 0,
            pos: Pos { line: 1, col: 0 },
            start_pos: Pos { line: 1, col: 1 },
        }
    }

    pub(crate) fn scan_tokens(&mut self) -> Result<&[Token<'_>], &[Diagnostic]> {
        while !self.is_at_end() {
            self.start = self.current;
            self.start_pos = Pos {
                line: self.pos.line,
                col: self.pos.col + 1,
            };
            self.scan_token();
        }
        self.add_token(Token::Eof(Pos {
            line: self.pos.line,
            col: self.pos.col + 1,
        }));

        if self.errors.is_empty() {
            Ok(&self.tokens)
        } else {
            Err(&self.errors)
        }
    }

    fn scan_token(&mut self) {
        let o = self.advance();
        let c = match o {
            None => return,
            Some(c) => c,
        };
        match c {
            '{' => self.add_token(Token::LeftBrace(self.pos)),
            '}' => self.add_token(Token::RightBrace(self.pos)),
            '[' => self.add_token(Token::LeftBracket(self.pos)),
            ']' => self.add_token(Token::RightBracket(self.pos)),
            ':' => self.add_token(Token::Colon(self.pos)),
            ',' => self.add_token(Token::Comma(self.pos)),
            ' ' | '\t' | '\r' => {}
            '\n' => {
                self.pos.line += 1;
                self.pos.col = 0;
            }
            '"' => {
                match self.string() {
                    Ok(token) => self.add_token(token),
                    Err(msg) => self.add_error(msg),
                }
            }
            '-' | '0'..='9' => {
                let token = self.number();
                self.add_token(token);
            }
            _ => {
                if self.is_alpha(c) {
                    self.keyword();
                } else {
                    self.add_error("Unexpected token.".to_string());
                }
            }
        }
    }

    fn add_token(&mut self, token: Token<'a>) {
        self.tokens.push(token);
    }

    fn add_error(&mut self, message: String) {
        let e = Diagnostic {
            message,
            pos: self.start_pos,
        };
        self.errors.push(e);
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn is_digit(&self, c: char) -> bool {
        c.is_ascii_digit()
    }

    fn is_alpha(&self, c: char) -> bool {
        c.is_alphabetic()
    }

    fn is_alnum(&self, c: char) -> bool {
        self.is_alpha(c) || self.is_digit(c)
    }

    fn advance(&mut self) -> Option<char> {
        match self.iter.next() {
            Some(c) => {
                self.pos.col += 1;
                self.current += c.len_utf8();
                Some(c)
            }
            None => None,
        }
    }

    fn peek(&mut self) -> Option<&char> {
        self.iter.peek()
    }

    fn string(&mut self) -> Result<Token<'a>, String> {
        let mut escape = false;
        loop {
            let c = self.peek();
            match c {
                Some('\\') => escape = true,
                Some('"') => {
                    if !escape {
                        break;
                    } else {
                        escape = false;
                    }
                }
                Some('n') | Some('t') => {
                    if escape {
                        escape = false;
                    }
                }
                Some('\n') | None => {
                    return Err("Unterminated string".to_string());
                }
                Some(_) => {}
            }
            self.advance();
        }

        self.advance();
        let lexeme = &self.source[self.start..self.current];
        let val = &self.source[self.start + 1..self.current - 1];
        Ok(Token::String {
            lexeme,
            val,
            pos: self.start_pos,
        })
    }

    fn number(&mut self) -> Token<'a> {
        self.digits();

        if let Some('.') = self.peek() {
            self.advance();
            self.digits();
        }

        let lexeme = &self.source[self.start..self.current];
        let val = lexeme.parse::<f64>().unwrap();
        Token::Number {
            lexeme,
            val,
            pos: self.start_pos,
        }
    }

    fn digits(&mut self) {
        while let Some(&c) = self.peek() {
            if self.is_digit(c) {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn keyword(&mut self) {
        while let Some(&c) = self.peek() {
            if self.is_alnum(c) {
                self.advance();
            } else {
                break;
            }
        }

        let lexeme = &self.source[self.start..self.current];
        match lexeme {
            "true" | "false" => self.add_token(Token::Bool {
                lexeme,
                val: lexeme.parse::<bool>().unwrap(),
                pos: self.start_pos,
            }),
            "null" => self.add_token(Token::Null {
                lexeme,
                pos: self.start_pos,
            }),
            _ => {
                let err_message = format!("{}: {}", "Unexpected token", lexeme);
                self.add_error(err_message);
            }
        }
    }
}
