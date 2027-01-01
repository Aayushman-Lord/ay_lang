// ################
// Tokens and stuff
// ################

use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    MODILUS,
    COMMA,
    KEYWORD, // if, else, ladder
    IDENITFIER,
    EQ,
    INT,
    FLOAT,
    BOOL,
    STRING,
    PLUS,
    MINUS,
    MUL,
    DIV,
    LPAREN,
    RPAREN,
    NL,
    // comprasion ops
    EQUALTO,
    NOTEQUALTO,
    GREATERTHAN,
    LESSTHAN,
    GREATERTHANEQUALTO,
    LESSTHANEQUALTO,
    // Statement tokens
    LCURLPAREN,
    RCURLPAREN,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub type_: TokenType,
    pub val_: Option<String>,
    pub line: String,
    pub line_number: usize,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let val = match &self.val_ {
            Option::Some(some) => writeln!(f, "TYPE: '{:?}' VALUE: '{}'", self.type_, some),
            Option::None => writeln!(f, "TYPE: '{:?}' VALUE:NULL", self.type_),
        };
        val
    }
}
