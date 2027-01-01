use core::{fmt, panic};
use std::collections::HashMap;
use std::{fs, vec};
// use std::env;

// ###########
// Error stuff
// ###########

enum ErrorType {
    UnexpectedError,
    SyntaxError,
    RuntimeError,
}

impl fmt::Display for ErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorType::UnexpectedError => write!(f, "Unexpected Error"),
            ErrorType::SyntaxError => write!(f, "Syntax Error"),
            ErrorType::RuntimeError => write!(f, "Runtime Error"),
        }
    }
}

struct AyError {
    error_type: ErrorType,
    message: String,
    line_number: usize,
    line: String,
}

fn render_error(err: AyError) {
    println!("{}: {}", err.error_type, err.message);
    println!();
    let line_size = err.line.len();
    let number_size = err.line_number.to_string().len();
    println!("{}| {}", err.line_number + 1, err.line);

    print!(" ");
    for mut j in 0..number_size {
        print!(" ");
        j += 1;
    }

    print!(" ");
    for mut i in 0..line_size {
        print!("^");
        i += 1;
    }
    println!();
    println!();
}

// ################
// Tokens and stuff
// ################
#[derive(Debug, PartialEq, Clone)]
enum TokenType {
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
struct Token {
    type_: TokenType,
    val_: Option<String>,
    line: String,
    line_number: usize,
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

// #############
//     LEXER
// #############

fn lexer(code: &str) -> Result<Vec<Token>, AyError> {
    let code = code.to_string();
    let lines: Vec<&str> = code.lines().collect();
    let mut count = 0;

    let code_chars: Vec<char> = code.chars().collect();
    let code_len = code_chars.len();

    let mut lexed_code: Vec<Token> = vec![];

    let mut line_number: usize = 0;

    while count < code_len {
        if code_chars[count] == ' ' || code_chars[count] == '\t' {
            count += 1;
            continue;
        }

        if code_chars[count].is_ascii_digit() {
            if code_len > count + 1 && code_chars[count].is_ascii_digit() {
                let mut is_float = false;

                let mut number: String = code_chars[count].to_string();

                if code_chars[count + 1] == '.' || code_chars[count + 1].is_ascii_digit() {
                    number = number + &code_chars[count + 1].to_string();
                    count += 1;
                }
                while code_len > count + 1 && code_chars[count + 1].is_ascii_digit() {
                    count += 1;
                    number = number + &code_chars[count].to_string();
                }
                if code_len > count + 1 && code_chars[count + 1] == '.' {
                    count += 1;
                    number = number + &code_chars[count].to_string();
                    is_float = true;

                    while code_len > count + 1 && code_chars[count + 1].is_ascii_digit() {
                        count += 1;
                        number = number + &code_chars[count].to_string();
                    }
                }
                if is_float {
                    lexed_code.push(Token {
                        type_: TokenType::FLOAT,
                        val_: Some(number),
                        line: lines[line_number].to_owned(),
                        line_number: line_number,
                    });
                    count += 1;
                    continue;
                }

                lexed_code.push(Token {
                    type_: TokenType::INT,
                    val_: Some(number),
                    line: lines[line_number].to_owned(),
                    line_number: line_number,
                });
                count += 1;
                continue;
            }

            lexed_code.push(Token {
                type_: TokenType::INT,
                val_: Some(code_chars[count].to_string()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });

            count += 1;
            continue;
        } else if code_chars[count] == '"' {
            count += 1;
            let mut str_ = String::from("");
            let mut found = false;
            loop {
                if code_chars.len() <= count {
                    break;
                }
                if code_chars[count] == '"' {
                    found = true;
                    break;
                }
                str_ += &code_chars[count].to_string();

                count += 1;
            }

            if !found {
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expected closing '\"'".to_owned(),
                    line_number,
                    line: lines[line_number].to_owned(),
                });
            }

            count += 1;
            lexed_code.push(Token {
                type_: TokenType::STRING,
                val_: Option::Some(str_),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            continue;
        } else if code_chars[count] == '+' {
            lexed_code.push(Token {
                type_: TokenType::PLUS,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '-' {
            lexed_code.push(Token {
                type_: TokenType::MINUS,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '*' {
            lexed_code.push(Token {
                type_: TokenType::MUL,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '/' {
            lexed_code.push(Token {
                type_: TokenType::DIV,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '{' {
            lexed_code.push(Token {
                type_: TokenType::LCURLPAREN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '}' {
            lexed_code.push(Token {
                type_: TokenType::RCURLPAREN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '(' {
            lexed_code.push(Token {
                type_: TokenType::LPAREN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == ')' {
            lexed_code.push(Token {
                type_: TokenType::RPAREN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
            continue;
        } else if code_chars[count] == '=' && count + 1 < code_len && code_chars[count + 1] == '=' {
            count += 2;
            lexed_code.push(Token {
                type_: TokenType::EQUALTO,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '=' {
            lexed_code.push(Token {
                type_: TokenType::EQ,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            count += 1;
        } else if code_chars[count] == '>' && count + 1 < code_len && code_chars[count + 1] == '=' {
            count += 2;
            lexed_code.push(Token {
                type_: TokenType::GREATERTHANEQUALTO,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '<' && count + 1 < code_len && code_chars[count + 1] == '=' {
            count += 2;
            lexed_code.push(Token {
                type_: TokenType::LESSTHANEQUALTO,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '!' && count + 1 < code_len && code_chars[count + 1] == '=' {
            count += 2;
            lexed_code.push(Token {
                type_: TokenType::NOTEQUALTO,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '>' {
            count += 1;
            lexed_code.push(Token {
                type_: TokenType::GREATERTHAN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '<' {
            count += 1;
            lexed_code.push(Token {
                type_: TokenType::LESSTHAN,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == ',' {
            count += 1;
            lexed_code.push(Token {
                type_: TokenType::COMMA,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == '%' {
            count += 1;
            lexed_code.push(Token {
                type_: TokenType::MODILUS,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'd'
            && count + 1 < code_len
            && code_chars[count + 1] == 'e'
            && count + 2 < code_len
            && code_chars[count + 2] == 'f'
            && count + 3 < code_len
            && code_chars[count + 3] == 'a'
            && count + 4 < code_len
            && code_chars[count + 4] == 'u'
            && count + 5 < code_len
            && code_chars[count + 5] == 'l'
            && count + 6 < code_len
            && code_chars[count + 6] == 't'
            && count + 7 < code_len
            && !code_chars[count + 7].is_alphanumeric()
        {
            count += 7;

            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("DEFAULT".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'r'
            && count + 1 < code_len
            && code_chars[count + 1] == 'e'
            && count + 2 < code_len
            && code_chars[count + 2] == 't'
            && count + 3 < code_len
            && code_chars[count + 3] == 'u'
            && count + 4 < code_len
            && code_chars[count + 4] == 'r'
            && count + 5 < code_len
            && code_chars[count + 5] == 'n'
            && count + 6 < code_len
            && !code_chars[count + 6].is_alphanumeric()
        {
            count += 6;

            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("RETURN".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'r'
            && count + 1 < code_len
            && code_chars[count + 1] == 'e'
            && count + 2 < code_len
            && code_chars[count + 2] == 't'
            && count + 3 < code_len
            && code_chars[count + 3] == 'u'
            && count + 4 < code_len
            && code_chars[count + 4] == 'r'
            && count + 5 < code_len
            && code_chars[count + 5] == 'n'
            && !count + 6 < code_len
        {
            count += 5;

            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("RETURN".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'b'
            && count + 1 < code_len
            && code_chars[count + 1] == 'r'
            && count + 2 < code_len
            && code_chars[count + 2] == 'e'
            && count + 3 < code_len
            && code_chars[count + 3] == 'a'
            && count + 4 < code_len
            && code_chars[count + 4] == 'k'
            && count + 5 < code_len
            && !code_chars[count + 5].is_alphanumeric()
        {
            count += 5;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("BREAK".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'l'
            && count + 1 < code_len
            && code_chars[count + 1] == 'e'
            && count + 2 < code_len
            && code_chars[count + 2] == 't'
            && count + 3 < code_len
            && !code_chars[count + 3].is_alphanumeric()
        {
            count += 4;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Option::Some("let".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 't'
            && count + 1 < code_len
            && code_chars[count + 1] == 'r'
            && count + 2 < code_len
            && code_chars[count + 2] == 'u'
            && count + 3 < code_len
            && code_chars[count + 3] == 'e'
            && count + 4 < code_len
            && !code_chars[count + 4].is_alphanumeric()
        {
            count += 4;
            lexed_code.push(Token {
                type_: TokenType::BOOL,
                val_: Option::Some("true".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 'f'
            && count + 1 < code_len
            && code_chars[count + 1] == 'a'
            && count + 2 < code_len
            && code_chars[count + 2] == 'l'
            && count + 3 < code_len
            && code_chars[count + 3] == 's'
            && count + 4 < code_len
            && code_chars[count + 4] == 'e'
            && count + 5 < code_len
            && !code_chars[count + 5].is_alphanumeric()
        {
            count += 5;
            lexed_code.push(Token {
                type_: TokenType::BOOL,
                val_: Option::Some("false".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == ';' || code_chars[count] == '\n' {
            lexed_code.push(Token {
                type_: TokenType::NL,
                val_: Option::None,
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
            if code_chars[count] == '\n' {
                line_number += 1;
            }
            count += 1;
        } else if code_chars[count] == 'i'
            && count + 1 < code_len
            && code_chars[count + 1] == 'f'
            && count + 2 < code_len
            && !code_chars[count + 2].is_alphanumeric()
        {
            count += 2;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Option::Some("IF".to_string()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 'e'
            && count + 1 < code_len
            && code_chars[count + 1] == 'l'
            && count + 2 < code_len
            && code_chars[count + 2] == 's'
            && count + 3 < code_len
            && code_chars[count + 3] == 'e'
            && count + 4 < code_len
            && !code_chars[count + 4].is_alphanumeric()
        {
            count += 4;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Option::Some("ELSE".to_string()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 'f'
            && count + 1 < code_len
            && code_chars[count + 1] == 'u'
            && count + 2 < code_len
            && code_chars[count + 2] == 'n'
            && count + 3 < code_len
            && code_chars[count + 3] == 'c'
            && count + 4 < code_len
            && !code_chars[count + 4].is_alphanumeric()
        {
            count += 4;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Option::Some("FUNC".to_string()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 'l'
            && count + 1 < code_len
            && code_chars[count + 1] == 'a'
            && count + 2 < code_len
            && code_chars[count + 2] == 'd'
            && count + 3 < code_len
            && code_chars[count + 3] == 'd'
            && count + 4 < code_len
            && code_chars[count + 4] == 'e'
            && count + 5 < code_len
            && code_chars[count + 5] == 'r'
            && count + 6 < code_len
            && !code_chars[count + 6].is_alphanumeric()
        {
            count += 6;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("LADDER".to_string()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else if code_chars[count] == 'w'
            && count + 1 < code_len
            && code_chars[count + 1] == 'h'
            && count + 2 < code_len
            && code_chars[count + 2] == 'i'
            && count + 3 < code_len
            && code_chars[count + 3] == 'l'
            && count + 4 < code_len
            && code_chars[count + 4] == 'e'
            && count + 5 < code_len
            && !code_chars[count + 5].is_alphanumeric()
        {
            count += 5;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("WHILE".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count] == 'c'
            && count + 1 < code_len
            && code_chars[count + 1] == 'o'
            && count + 2 < code_len
            && code_chars[count + 2] == 'n'
            && count + 3 < code_len
            && code_chars[count + 3] == 't'
            && count + 4 < code_len
            && code_chars[count + 4] == 'i'
            && count + 5 < code_len
            && code_chars[count + 5] == 'n'
            && count + 6 < code_len
            && code_chars[count + 6] == 'u'
            && count + 7 < code_len
            && code_chars[count + 7] == 'e'
            && count + 8 < code_len
            && !code_chars[count + 8].is_alphanumeric()
        {
            count += 8;
            lexed_code.push(Token {
                type_: TokenType::KEYWORD,
                val_: Some("CONTINUE".to_owned()),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            });
        } else if code_chars[count].is_ascii_alphabetic() {
            let mut id_string = String::from("");

            while count < code_len
                && (code_chars[count].is_ascii_alphabetic()
                    || code_chars[count] == '_'
                    || code_chars[count].is_numeric())
            {
                id_string += code_chars[count].to_string().as_ref();
                count += 1;
            }

            lexed_code.push(Token {
                type_: TokenType::IDENITFIER,
                val_: Option::Some(id_string),
                line: lines[line_number].to_owned(),
                line_number: line_number,
            })
        } else {
            return Err(AyError {
                error_type: ErrorType::UnexpectedError,
                message: format!("Unexpected token: '{}'", code_chars[count]),
                line_number: line_number,
                line: lines[line_number].to_owned(),
            });
        }
    }

    Ok(lexed_code)
}

// ##########
//   NODES
// ##########

//AST Node
#[derive(Debug, Clone)]
enum ASTNode {
    Boolean(BoolNode),
    Number(NumberNode),
    BinaryOp(BinOpNode),
    UnaryOp(UnaryOpNode),
    VariableDeclareation(VariableDeclareationNode),
    Identifier_(Identifier),
    Comprasion(CompOpNode),
    String(StringNode),
    If(IfNode),
    Ladder(LadderNode),
    Keyword(SingleKeywordNode),
    While(WhileNode),
    Func(FuncNode),
    FuncCall(FuncCallNode),
    Return(ReturnNode),
}

// StringNode
#[derive(Debug, Clone)]
struct StringNode {
    value: Option<String>,
}

// BoolNode
#[derive(Debug, Clone)]
struct BoolNode {
    token: Token,
}

// NumberNode
#[derive(Clone, Debug)]
struct NumberNode {
    token: Token,
}
impl fmt::Display for NumberNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Type: 'NumberNode' Number: '{}'", self.token)
    }
}

// BinOpNode
#[derive(Debug, Clone)]
struct BinOpNode {
    left_node: Box<ASTNode>,
    op: TokenType,
    right_node: Box<ASTNode>,
}
impl fmt::Display for BinOpNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "left_node: {:?} operator: {:?} right_node: {:?} ",
            self.left_node, self.op, self.right_node
        )?;
        Ok(())
    }
}

// UnaryOpNode
#[derive(Debug, Clone)]
struct UnaryOpNode {
    operand: Box<ASTNode>,
    op: TokenType,
}
impl fmt::Display for UnaryOpNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Op: {:?}  Token: {:?}", self.op, self.operand)?;
        Ok(())
    }
}

// VariableDeclareationNode
#[derive(Debug, Clone)]
struct VariableDeclareationNode {
    var_name: String,
    value: Box<ASTNode>,
}

// Identifier
#[derive(Debug, Clone)]
struct Identifier {
    name: String,
}

// CompOpNode
#[derive(Debug, Clone)]
struct CompOpNode {
    left: Box<ASTNode>,
    op: TokenType,
    right: Box<ASTNode>,
}

// IfNode
#[derive(Debug, Clone)]
struct IfNode {
    condition: Box<Option<ASTNode>>,
    body: Vec<ASTNode>,
    else_body: Option<Vec<ASTNode>>,
}

// LadderNode
#[derive(Debug, Clone)]
struct LadderNode {
    ladder_list: Vec<(ASTNode, Vec<ASTNode>)>,
}

// SingleKeywordNode
#[derive(Debug, Clone)]
struct SingleKeywordNode {
    val_: String,
}

// WhileNode
#[derive(Debug, Clone)]
struct WhileNode {
    conditon: Box<ASTNode>,
    body: Option<Vec<ASTNode>>,
}

// FuncNode
#[derive(Debug, Clone)]
struct FuncNode {
    identifier: String,
    args: Vec<String>,
    body: Vec<ASTNode>,
}

// FuncCallNode
#[derive(Debug, Clone)]
struct FuncCallNode {
    identifier: String,
    args: Vec<ASTNode>,
}

// ReturnNode
#[derive(Debug, Clone)]
struct ReturnNode {
    expr: Option<Box<ASTNode>>,
}

// ###########
//   PARSER
// ###########
struct Parser {
    tokens: Vec<Token>,
    index: usize,
    current_token: Option<Token>,
}

impl Parser {
    fn parse(&mut self) -> Result<Vec<ASTNode>, AyError> {
        let mut statements: Vec<ASTNode> = vec![];

        while self.index < self.tokens.len() {
            let node = self.statement();
            statements.push(match node {
                Ok(n) => n,
                Err(e) => return Err(e),
            });

            if self.current_token.is_none() {
                return Ok(statements);
            }

            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                self.advance();
            }
        }
        Ok(statements)
    }

    fn advance(&mut self) -> Option<Token> {
        self.index += 1;

        if self.index < self.tokens.len() {
            self.current_token = Some(self.tokens[self.index].clone());
            return self.current_token.clone();
        }
        self.current_token = Option::None;
        return self.current_token.clone();
    }

    // WARNING: USE VERY CAREFULLY
    fn deadvance(&mut self) -> Option<Token> {
        self.index -= 1;

        if self.index < self.tokens.len() && self.index > 0 {
            self.current_token = Some(self.tokens[self.index].clone());
            return self.current_token.clone();
        }
        self.current_token = None;
        return self.current_token.clone();
    }

    fn factor(&mut self) -> Result<ASTNode, AyError> {
        if self.current_token.is_none() {
            while self.current_token.is_none() {
                self.deadvance(); // Used 'very carefully
            }
            return Err(AyError {
                error_type: ErrorType::SyntaxError,
                message: "Expected a factor found none".to_owned(),
                line_number: self.current_token.as_ref().unwrap().line_number,
                line: self.current_token.as_ref().unwrap().line.clone(),
            });
        }

        let token = self.current_token.as_ref().unwrap().clone();
        // Handles Numerical factors
        match token.type_ {
            TokenType::PLUS | TokenType::MINUS => {
                let op = token.type_.clone();
                self.advance();
                let operand = self.factor();
                return Ok(ASTNode::UnaryOp(UnaryOpNode {
                    operand: Box::new(operand?),
                    op,
                }));
            }

            TokenType::INT | TokenType::FLOAT => {
                self.advance();
                return Ok(ASTNode::Number(NumberNode { token: token }));
            }

            TokenType::BOOL => {
                self.advance();
                Ok(ASTNode::Boolean(BoolNode { token: token }))
            }

            TokenType::IDENITFIER => {
                self.advance();
                let identifier = token.val_.unwrap();

                // Process func call
                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::LPAREN)
                {
                    let identifier = identifier;
                    self.advance();
                    let mut args: Vec<ASTNode> = vec![];

                    while self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ != TokenType::RPAREN)
                    {
                        if self
                            .current_token
                            .as_ref()
                            .is_some_and(|t| t.type_ == TokenType::RPAREN)
                        {
                            break;
                        }
                        while self
                            .current_token
                            .as_ref()
                            .is_some_and(|t| t.type_ == TokenType::NL)
                        {
                            self.advance();
                        }

                        let stuff = self.comprasion()?;
                        args.push(stuff);

                        if self
                            .current_token
                            .as_ref()
                            .is_some_and(|t| t.type_ == TokenType::COMMA)
                        {
                            self.advance();
                            continue;
                        }

                        if self
                            .current_token
                            .as_ref()
                            .is_some_and(|t| t.type_ == TokenType::RPAREN)
                        {
                            break;
                        }

                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected a comma or rparen".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }

                    if self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ != TokenType::RPAREN)
                    {
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected rparen".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                    self.advance();

                    return Ok(ASTNode::FuncCall(FuncCallNode {
                        identifier: identifier,
                        args: args,
                    }));
                }
                Ok(ASTNode::Identifier_(Identifier { name: identifier }))
            }

            TokenType::STRING => {
                self.advance();
                Ok(ASTNode::String(StringNode { value: token.val_ }))
            }

            TokenType::LPAREN => {
                self.advance();
                let exp = self.expression()?;

                if self.current_token.is_some()
                    && self.current_token.as_ref().unwrap().type_ == TokenType::RPAREN
                {
                    self.advance();
                    if exp.is_some() {
                        return Ok(exp.unwrap());
                    } else {
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected expression found None".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                }
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expected a rparen".to_owned(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                });
            }

            _ => {
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: format!(
                        "Unexpected token Type:'{:?}', Value: '{}'",
                        token.type_,
                        match token.val_ {
                            Some(s) => s,
                            None => "It doesnt not has a value".to_string(),
                        }
                    ),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                });
            }
        }
    }

    fn term(&mut self) -> Result<ASTNode, AyError> {
        let left = self.factor()?;

        let mut trm: BinOpNode;

        if self.current_token.as_ref().is_some()
            && matches!(
                self.current_token.as_ref().unwrap().type_,
                TokenType::DIV | TokenType::MUL | TokenType::MODILUS
            )
        {
            let op_token = self.current_token.clone();
            self.advance();
            let right = self.factor();

            trm = BinOpNode {
                left_node: Box::new(left),
                right_node: Box::new(right?),
                op: op_token.unwrap().type_,
            };

            while self.current_token.as_ref().is_some()
                && matches!(
                    self.current_token.as_ref().unwrap().type_,
                    TokenType::MUL | TokenType::DIV
                )
            {
                let left_node = trm.clone();
                let op = self.current_token.as_ref().unwrap().clone();
                self.advance();
                let right_node = self.factor();

                trm = BinOpNode {
                    left_node: Box::new(ASTNode::BinaryOp(left_node)),
                    op: op.type_,
                    right_node: Box::new(right_node?),
                };
            }

            return Ok(ASTNode::BinaryOp(trm));
        }
        Ok(left)
    }

    fn arithmetic(&mut self) -> Result<ASTNode, AyError> {
        let left = self.term()?;
        let mut trm: BinOpNode;

        if self.current_token.as_ref().is_some()
            && matches!(
                self.current_token.as_ref().unwrap().type_,
                TokenType::PLUS | TokenType::MINUS
            )
        {
            let op_token = self.current_token.clone();
            self.advance();
            let right = self.term();

            trm = BinOpNode {
                left_node: Box::new(left),
                right_node: Box::new(right?),
                op: op_token.unwrap().type_,
            };

            while self.current_token.as_ref().is_some()
                && matches!(
                    self.current_token.as_ref().unwrap().type_,
                    TokenType::MINUS | TokenType::PLUS
                )
            {
                let left_node = trm.clone();
                let op = self.current_token.as_ref().unwrap().clone();
                self.advance();
                let right_node = self.term();

                trm = BinOpNode {
                    left_node: Box::new(ASTNode::BinaryOp(left_node)),
                    op: op.type_,
                    right_node: Box::new(right_node?),
                };
            }

            return Ok(ASTNode::BinaryOp(trm));
        }
        Ok(left)
    }

    fn comprasion(&mut self) -> Result<ASTNode, AyError> {
        let left = self.arithmetic()?;

        let mut trm: CompOpNode;

        if self.current_token.as_ref().is_some()
            && matches!(
                self.current_token.as_ref().unwrap().type_,
                TokenType::EQUALTO
                    | TokenType::GREATERTHAN
                    | TokenType::NOTEQUALTO
                    | TokenType::LESSTHAN
                    | TokenType::GREATERTHANEQUALTO
                    | TokenType::LESSTHANEQUALTO
            )
        {
            let op_token = self.current_token.clone();
            self.advance();
            let right = self.arithmetic();

            trm = CompOpNode {
                left: Box::new(left),
                right: Box::new(right?),
                op: op_token.unwrap().type_,
            };

            while self.current_token.as_ref().is_some()
                && matches!(
                    self.current_token.as_ref().unwrap().type_,
                    TokenType::EQUALTO
                        | TokenType::GREATERTHAN
                        | TokenType::NOTEQUALTO
                        | TokenType::LESSTHAN
                        | TokenType::GREATERTHANEQUALTO
                        | TokenType::LESSTHANEQUALTO
                )
            {
                let left_node = trm.clone();
                let op = self.current_token.as_ref().unwrap().clone();
                self.advance();
                let right_node = self.arithmetic();

                trm = CompOpNode {
                    left: Box::new(ASTNode::Comprasion(left_node)),
                    op: op.type_,
                    right: Box::new(right_node?),
                };
            }

            return Ok(ASTNode::Comprasion(trm));
        }

        return Ok(left);
    }

    fn expression(&mut self) -> Result<Option<ASTNode>, AyError> {
        if self.current_token.is_none() {
            while self.current_token.is_none() {
                self.deadvance(); // Used 'very carefully
            }
            return Err(AyError {
                error_type: ErrorType::SyntaxError,
                message: "Expected a factor found none".to_owned(),
                line_number: self.current_token.as_ref().unwrap().line_number,
                line: self.current_token.as_ref().unwrap().line.clone(),
            });
        }

        // process continue
        if self
            .current_token
            .as_ref()
            .is_some_and(|t| t.type_ == TokenType::KEYWORD)
            && self
                .current_token
                .as_ref()
                .is_some_and(|t| t.val_ == Some("CONTINUE".to_owned()))
        {
            self.advance();
            return Ok(Some(ASTNode::Keyword(SingleKeywordNode {
                val_: "CONTINUE".to_owned(),
            })));
        }

        // process break
        if self
            .current_token
            .as_ref()
            .is_some_and(|t| t.type_ == TokenType::KEYWORD)
            && self
                .current_token
                .as_ref()
                .is_some_and(|t| t.val_ == Some("BREAK".to_owned()))
        {
            self.advance();
            return Ok(Some(ASTNode::Keyword(SingleKeywordNode {
                val_: "BREAK".to_owned(),
            })));
        }

        // process default
        if self.current_token.as_ref().unwrap().type_ == TokenType::KEYWORD
            && self.current_token.as_ref().unwrap().val_ == Option::Some("DEFAULT".to_owned())
        {
            self.advance();
            return Ok(Some(ASTNode::Keyword(SingleKeywordNode {
                val_: "DEFAULT".to_owned(),
            })));
        }

        // process return
        if self
            .current_token
            .as_ref()
            .is_some_and(|t| t.type_ == TokenType::KEYWORD)
            && self
                .current_token
                .as_ref()
                .is_some_and(|t| t.val_ == Some("RETURN".to_owned()))
        {
            self.advance();
            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }

                return Ok(Some(ASTNode::Return(ReturnNode { expr: None })));
            }
            if self.current_token.is_some() {
                let return_stuff = self.expression()?;
                self.advance();
                return Ok(Some(ASTNode::Return(ReturnNode {
                    expr: Some(Box::new(return_stuff.unwrap())),
                })));
            }
        }

        // Process variables
        if self.current_token.as_ref().unwrap().type_ == TokenType::KEYWORD
            && self.current_token.as_ref().unwrap().val_ == Option::Some("let".to_owned())
        {
            self.advance();
            if self.current_token.as_ref().unwrap().type_ != TokenType::IDENITFIER {
                if self.current_token.is_none() {
                    while self.current_token.is_none() {
                        self.deadvance(); // Used 'very carefully
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected an identifier found none".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }

                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expectd an identifier".to_owned(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                });
            }
            let var_name = self.current_token.clone().unwrap().val_.unwrap();
            self.advance();

            if self.current_token.as_ref().unwrap().type_ != TokenType::EQ {
                if self.current_token.is_none() {
                    while self.current_token.is_none() {
                        self.deadvance(); // Used 'very carefully
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected a factor found none".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expected '='".to_string(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.to_string(),
                });
            }
            self.advance();

            let var_value = self.comprasion()?;

            return Ok(Some(ASTNode::VariableDeclareation(
                VariableDeclareationNode {
                    var_name: var_name,
                    value: Box::new(var_value),
                },
            )));
        }

        return Ok(Some(self.comprasion()?));
    }

    fn statement(&mut self) -> Result<ASTNode, AyError> {
        if self.current_token.is_none() {
            return Ok(match self.expression()? {
                Some(s) => s,
                None => {
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                        message: "Expression returned none.".to_string(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                    });
                }
            });
        }

        let current_token = self.current_token.clone().unwrap();

        // Process if/if-else statements
        if self
            .current_token
            .as_ref()
            .is_some_and(|t| t.type_ == TokenType::KEYWORD)
            && current_token.val_ == Option::Some("IF".to_string())
        {
            self.advance();
            while self.current_token.clone().unwrap().type_ == TokenType::NL {
                self.advance();
            }

            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::LCURLPAREN)
            {}
            let condition = self.expression()?;

            let mut else_body: Vec<ASTNode> = vec![];

            let mut if_body: Vec<ASTNode> = vec![];

            if self.current_token.clone().unwrap().type_ != TokenType::LCURLPAREN {
                while self.current_token.clone().unwrap().type_ == TokenType::NL {
                    self.advance();
                }
                if_body.push(self.statement()?);
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }
                if self.current_token.clone().unwrap().type_ == TokenType::KEYWORD
                    && self.current_token.clone().unwrap().val_ == Some("ELSE".to_string())
                {
                    self.advance();
                    if self.current_token.clone().unwrap().type_ != TokenType::LCURLPAREN {
                        self.advance();

                        while self.current_token.clone().unwrap().type_ == TokenType::NL {
                            self.advance();
                        }

                        else_body.push(self.statement()?);
                    }

                    if !else_body.is_empty() {
                        return Ok(ASTNode::If(IfNode {
                            condition: Box::new(condition),
                            body: if_body,
                            else_body: Some(else_body),
                        }));
                    }
                }
                return Ok(ASTNode::If(IfNode {
                    condition: Box::new(condition),
                    body: if_body,
                    else_body: Option::None,
                }));
            }
            self.advance();

            while self.current_token.clone().unwrap().type_ != TokenType::RCURLPAREN {
                while self.current_token.clone().unwrap().type_ == TokenType::NL {
                    self.advance();
                }
                if self.current_token.clone().unwrap().type_ == TokenType::RCURLPAREN {
                    break;
                }
                if_body.push(self.statement()?);
                self.advance();
            }
            self.advance();
            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::KEYWORD)
                && self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.val_ == Some("ELSE".to_string()))
            {
                self.advance();
                if self.current_token.clone().unwrap().type_ == TokenType::LCURLPAREN {
                    self.advance();
                    while self.current_token.clone().unwrap().type_ != TokenType::RCURLPAREN {
                        while self.current_token.clone().unwrap().type_ == TokenType::NL {
                            self.advance();
                        }
                        if self.current_token.clone().unwrap().type_ == TokenType::RCURLPAREN {
                            break;
                        }
                        else_body.push(self.statement()?);
                        self.advance();
                    }
                    self.advance();
                }

                if !else_body.is_empty() {
                    return Ok(ASTNode::If(IfNode {
                        condition: Box::new(condition),
                        body: if_body,
                        else_body: Some(else_body),
                    }));
                }
            }

            self.advance();
            return Ok(ASTNode::If(IfNode {
                condition: Box::new(condition),
                body: if_body,
                else_body: Option::None,
            }));
        }

        // Process Ladder.
        if self.current_token.as_ref().is_some_and(|t|t.type_ == TokenType::KEYWORD) // ladder statement
            && current_token.val_ == Option::Some("LADDER".to_string())
        {
            self.advance();
            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                self.advance();
            }
            if self.current_token.clone().unwrap().type_ != TokenType::LCURLPAREN {
                if self.current_token.is_none() {
                    while self.current_token.is_none() {
                        self.deadvance(); // Used 'very carefully
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected '{' found none".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
            }
            self.advance();

            let mut ladder_list: Vec<(ASTNode, Vec<ASTNode>)> = vec![];

            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                self.advance();
            }

            loop {
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }
                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::RCURLPAREN)
                {
                    break;
                }

                let condition = self.expression()?;

                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }
                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::LCURLPAREN)
                {
                    if self.current_token.is_none() {
                        while self.current_token.is_none() {
                            self.deadvance(); // Used 'very carefully
                        }
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected a '{' found none".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expectd a '{'.".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                self.advance();

                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }

                let mut nodes: Vec<ASTNode> = vec![];
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::RCURLPAREN)
                {
                    let node = self.statement()?;
                    nodes.push(node);
                    while self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::NL)
                    {
                        self.advance();
                    }
                }

                ladder_list.push((
                    match condition {
                        Some(s) => s,
                        None => {
                            return Err(AyError {
                                error_type: ErrorType::SyntaxError,
                                message: "Expected a condition found none".to_string(),
                                line_number: self.current_token.as_ref().unwrap().line_number,
                                line: self.current_token.as_ref().unwrap().line.clone(),
                            });
                        }
                    },
                    nodes,
                ));
                self.advance();
            }

            self.advance();
            return Ok(ASTNode::Ladder(LadderNode {
                ladder_list: ladder_list,
            }));
        }

        // Process while loop
        if self.current_token.as_ref().is_some_and(|t| t.type_ == TokenType::KEYWORD) // ladder statement
            && current_token.val_ == Option::Some("WHILE".to_string())
        {
            self.advance();
            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                self.advance();
            }
            let condition = match self.expression()? {
                Some(s) => s,
                None => {
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                        message: "Expression returned none.".to_string(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                    });
                }
            };
            let mut body: Vec<ASTNode> = vec![];
            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ != TokenType::LCURLPAREN)
            {
                body.push(self.statement()?);
                return Ok(ASTNode::While(WhileNode {
                    conditon: Box::new(condition),
                    body: Some(body),
                }));
            }
            self.advance();
            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::NL)
            {
                self.advance();
            }

            while self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ != TokenType::RCURLPAREN)
            {
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::NL)
                {
                    self.advance();
                }
                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::RCURLPAREN)
                {
                    break;
                }
                body.push(self.statement()?);
            }
            self.advance();

            if body.is_empty() {
                return Ok(ASTNode::While(WhileNode {
                    conditon: Box::new(condition),
                    body: None,
                }));
            }
            return Ok(ASTNode::While(WhileNode {
                conditon: Box::new(condition),
                body: Some(body),
            }));
        }

        // Process function node
        if self.current_token.as_ref().is_some_and(|t| t.type_ == TokenType::KEYWORD) // ladder statement
            && current_token.val_ == Option::Some("FUNC".to_string())
        {
            self.advance();

            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ != TokenType::IDENITFIER)
            {
                if self.current_token.is_none() {
                    while self.current_token.is_none() {
                        self.deadvance(); // Used 'very carefully
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected an identifier found none".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expectd an identifier".to_owned(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                });
            }

            let identifier = self.current_token.clone().unwrap().val_.unwrap();
            self.advance();
            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ != TokenType::LPAREN)
            {
                if self.current_token.is_none() {
                    while self.current_token.is_none() {
                        self.deadvance(); // Used 'very carefully
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected a '{' found none".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    message: "Expected '{'".to_owned(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                });
            }
            self.advance();

            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::RPAREN)
            {
                self.advance();

                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::LCURLPAREN)
                {
                    if self.current_token.is_none() {
                        while self.current_token.is_none() {
                            self.deadvance(); // Used 'very carefully
                        }
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected a '{' found none".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expectd a '{'".to_string(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                self.advance();
                let mut body: Vec<ASTNode> = vec![];
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::RCURLPAREN)
                {
                    if self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::LCURLPAREN)
                    {
                        self.advance();
                    }
                    while self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::NL)
                    {
                        self.advance();
                    }
                    if self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::RCURLPAREN)
                    {
                        break;
                    }
                    body.push(self.statement()?);
                }
                self.advance();

                return Ok(ASTNode::Func(FuncNode {
                    identifier: identifier,
                    args: vec![],
                    body: body,
                }));
            }

            let mut args: Vec<String> = vec![];

            if self
                .current_token
                .as_ref()
                .is_some_and(|t| t.type_ == TokenType::IDENITFIER)
            {
                let mut _identifier_arg = String::from("");
                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ == TokenType::IDENITFIER)
                {
                    _identifier_arg = self.current_token.clone().unwrap().val_.unwrap();
                    self.advance();
                    args.push(_identifier_arg);
                }

                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::RPAREN)
                {
                    if self.current_token.is_none() {
                        while self.current_token.is_none() {
                            self.deadvance(); // Used 'very carefully
                        }
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected a factor found none".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected a ')'".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                self.advance();

                if self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::LCURLPAREN)
                {
                    if self.current_token.is_none() {
                        while self.current_token.is_none() {
                            self.deadvance(); // Used 'very carefully
                        }
                        return Err(AyError {
                            error_type: ErrorType::SyntaxError,
                            message: "Expected a '{' found none".to_owned(),
                            line_number: self.current_token.as_ref().unwrap().line_number,
                            line: self.current_token.as_ref().unwrap().line.clone(),
                        });
                    }
                    return Err(AyError {
                        error_type: ErrorType::SyntaxError,
                        message: "Expected a '{'".to_owned(),
                        line_number: self.current_token.as_ref().unwrap().line_number,
                        line: self.current_token.as_ref().unwrap().line.clone(),
                    });
                }
                self.advance();

                let mut body: Vec<ASTNode> = vec![];

                while self
                    .current_token
                    .as_ref()
                    .is_some_and(|t| t.type_ != TokenType::RCURLPAREN)
                {
                    if self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::LCURLPAREN)
                    {
                        self.advance();
                    }
                    while self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::NL)
                    {
                        self.advance();
                    }
                    if self
                        .current_token
                        .as_ref()
                        .is_some_and(|t| t.type_ == TokenType::RCURLPAREN)
                    {
                        break;
                    }
                    body.push(self.statement()?);
                }
                self.advance();

                return Ok(ASTNode::Func(FuncNode {
                    identifier: identifier,
                    args: args,
                    body: body,
                }));
            }
        }

        Ok(match self.expression()? {
            Some(s) => s,
            None => {
                return Err(AyError {
                    error_type: ErrorType::SyntaxError,
                    line: self.current_token.as_ref().unwrap().line.clone(),
                    message: "Expression returned none.".to_string(),
                    line_number: self.current_token.as_ref().unwrap().line_number,
                });
            }
        })
    }
}

// ############
// Interpreter
// ############
struct Interpreter {
    var_list: HashMap<String, DTypes>,
    func_register: HashMap<String, (Vec<String>, Vec<ASTNode>)>,
}

#[derive(Debug, Clone)]
enum DTypes {
    NULL,
    float(f64),
    str(String),
    boolean(bool),
    keyword(String),
    Return(Box<DTypes>),
}

fn to_bool(s: String) -> bool {
    if s == "true" {
        return true;
    } else if s == "false" {
        return false;
    } else {
        panic!("to_bool: Error: expected \"true\" or \"false\".")
    }
}

impl Interpreter {
    fn visit(&mut self, node: ASTNode) -> Result<DTypes, AyError> {
        match node {
            ASTNode::Boolean(b_node) => {
                return Ok(DTypes::boolean(match b_node.token.val_ {
                    Some(s) => to_bool(s),
                    None => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: "Expected a bool(like true or false)".to_owned(),
                            line_number: b_node.token.line_number,
                            line: b_node.token.line,
                        });
                    }
                }));
            }

            ASTNode::Number(number) => {
                let num_str = match number.token.val_ {
                    Some(s) => s,
                    None => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: "Expected a number found none".to_owned(),
                            line_number: number.token.line_number,
                            line: number.token.line,
                        });
                    }
                };
                let num: f64 = num_str.parse().unwrap();
                return Ok(DTypes::float(num));
            }

            ASTNode::UnaryOp(u_node) => {
                let op = u_node.op;
                if op == TokenType::PLUS {
                    let mut value = Self::visit(self, *u_node.operand)?;

                    match value {
                        DTypes::float(f) => return Ok(DTypes::float(f * 1.0)),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: "Expected a number".to_owned(),
                                line_number: 0,
                                line: "Cannot show this line bcz im lazy as f.".to_owned(),
                            });
                        }
                    };
                } else if op == TokenType::MINUS {
                    let mut value = Self::visit(self, *u_node.operand)?;

                    match value {
                        DTypes::float(f) => return Ok(DTypes::float(f * -1.0)),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: "Expected a number".to_owned(),
                                line_number: 0,
                                line: "I can't show the line bcz im lazy as f.".to_owned(),
                            });
                        }
                    };
                } else {
                    return Err(AyError {
                        error_type: ErrorType::RuntimeError,
                        message: format!("Unkown operator used '{:?}'", op),
                        line_number: 0,
                        line: "can't show the fking line bcz im lazy.".to_owned(),
                    });
                }
            }

            ASTNode::BinaryOp(b_node) => {
                let op = b_node.op;
                let left = self.visit(*b_node.left_node)?;
                let right = self.visit(*b_node.right_node)?;

                match (left.clone(), right.clone()) {
                    (DTypes::float(l), DTypes::float(r)) => match op {
                        TokenType::PLUS => Ok(DTypes::float(l + r)),
                        TokenType::MINUS => Ok(DTypes::float(l - r)),
                        TokenType::MUL => Ok(DTypes::float(l * r)),
                        TokenType::DIV => Ok(DTypes::float(l / r)),
                        TokenType::MODILUS => Ok(DTypes::float(l % r)),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!("Unkown operator used '{:?}'", op),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    (DTypes::str(l), DTypes::float(r)) => match op {
                        TokenType::PLUS => Ok(DTypes::str(l + &r.to_string())),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!(
                                    "cant do this operation on string and float i.e string {:?} float ",
                                    op
                                ),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    (DTypes::float(l), DTypes::str(r)) => match op {
                        TokenType::PLUS => Ok(DTypes::str(l.to_string() + &r)),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!(
                                    "cant do this operation on string and float i.e float {:?} string ",
                                    op
                                ),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    (DTypes::str(l), DTypes::str(r)) => match op {
                        TokenType::PLUS => Ok(DTypes::str(l + &r)),
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!(
                                    "cant do this operation on string and string i.e string {:?} string ",
                                    op
                                ),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    _ => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: format!(
                                "cant do this operation on {:?} and {:?} i.e {:?} {:?} {:?} ",
                                left, right, left, op, right
                            ),
                            line_number: 0,
                            line: "can't show line, im lazy".to_owned(),
                        });
                    }
                }
            }

            ASTNode::Comprasion(b_node) => {
                let op = b_node.op;
                let left = self.visit(*b_node.left)?;
                let right = self.visit(*b_node.right)?;

                match (left.clone(), right.clone()) {
                    (DTypes::float(l), DTypes::float(r)) => match op {
                        TokenType::EQUALTO => {
                            if l == r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        TokenType::NOTEQUALTO => {
                            if l != r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        TokenType::LESSTHAN => {
                            if l < r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        TokenType::GREATERTHAN => {
                            if l > r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        TokenType::LESSTHANEQUALTO => {
                            if l <= r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        TokenType::GREATERTHANEQUALTO => {
                            if l >= r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!("Cannot use '{:?}' in comprasion bro.", op),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    (DTypes::str(l), DTypes::str(r)) => match op {
                        TokenType::EQUALTO => {
                            if l == r {
                                return Ok(DTypes::boolean(true));
                            }
                            return Ok(DTypes::boolean(false));
                        }
                        _ => {
                            return Err(AyError {
                                error_type: ErrorType::RuntimeError,
                                message: format!("cant do this operation on string: '{:?}' ", op),
                                line_number: 0,
                                line: "can't show line, im lazy".to_owned(),
                            });
                        }
                    },
                    _ => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: format!("can't compare {:?} with {:?}", left, right),
                            line_number: 0,
                            line: "can't show line, im lazy".to_owned(),
                        });
                    }
                }
            }

            ASTNode::VariableDeclareation(v_node) => {
                let node = *v_node.value;
                let value = self.visit(node)?;

                self.var_list
                    .insert(v_node.var_name.to_string(), value.clone());

                Ok(value)
            }

            ASTNode::Identifier_(id_node) => {
                let var_name = id_node.name.clone();
                let result = match self.var_list.get(&var_name) {
                    Some(s) => s,
                    None => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: format!("cannot find this variable '{:?}'", id_node),
                            line_number: 0,
                            line: "can't show line, im lazy".to_owned(),
                        });
                    }
                };

                Ok(result.clone())
            }

            ASTNode::String(str_node) => {
                if str_node.value == Option::None {
                    return Ok(DTypes::str(String::from("")));
                }
                Ok(DTypes::str(str_node.value.unwrap()))
            }

            ASTNode::If(if_node) => {
                let mut condition = self.visit(if_node.condition.unwrap())?;

                match condition {
                    DTypes::boolean(b) => {
                        if b == true {
                            for node in if_node.body {
                                match self.visit(node)? {
                                    DTypes::Return(r) => {
                                        return Ok(DTypes::Return(r));
                                    }
                                    _ => (),
                                };
                            }
                        } else if let Some(nodes) = if_node.else_body {
                            for node in nodes {
                                match self.visit(node)? {
                                    DTypes::Return(r) => {
                                        return Ok(DTypes::Return(r));
                                    }
                                    _ => (),
                                };
                            }
                        }

                        return Ok(DTypes::NULL);
                    }
                    _ => {
                        return Err(AyError {
                            error_type: ErrorType::RuntimeError,
                            message: format!("Expected a condition found '{:?}'", condition),
                            line_number: 0,
                            line: "can't show line, im lazy".to_owned(),
                        });
                    }
                }
            }

            ASTNode::Keyword(k_node) => {
                return Ok(DTypes::keyword(k_node.val_));
            }

            ASTNode::Ladder(l_node) => {
                let list = l_node.ladder_list;

                for steps in list {
                    let condition = self.visit(steps.0.clone())?;
                    let nodes = steps.1;

                    match condition {
                        DTypes::boolean(b) => {
                            if b {
                                for node in nodes {
                                    match node.clone() {
                                        ASTNode::Keyword(k) => {
                                            if k.val_ == "BREAK" {
                                                break;
                                            }
                                        }
                                        _ => (),
                                    }

                                    match self.visit(node)? {
                                        DTypes::Return(r) => {
                                            return Ok(DTypes::Return(r));
                                        }
                                        _ => (),
                                    };
                                }
                                break;
                            }
                        }
                        DTypes::keyword(k) => {
                            if k == "DEFAULT" {
                                for node in nodes {
                                    match self.visit(node)? {
                                        DTypes::Return(r) => {
                                            return Ok(DTypes::Return(r));
                                        }
                                        _ => (),
                                    };
                                }
                                return Ok(DTypes::NULL);
                            } else {
                                return Err(AyError {
                                    error_type: ErrorType::RuntimeError,
                                    message: format!("cannot use '{:?}' as a condition.", k),
                                    line_number: 0,
                                    line: "can't show line, im lazy".to_owned(),
                                });
                            }
                        }
                        _ => panic!("Interpreter: Error: expected a bool as condition."),
                    }
                }

                Ok(DTypes::NULL)
            }

            ASTNode::While(w_node) => {
                if w_node.body.is_none() {
                    return Ok(DTypes::NULL);
                }

                let nodes = w_node.body.unwrap();
                loop {
                    let condition = self.visit(*w_node.conditon.clone())?;
                    match condition {
                        DTypes::boolean(b) => {
                            if !b {
                                break;
                            }
                            let mut continue_ = false;
                            for node in &nodes {
                                match self.visit(node.to_owned())? {
                                    DTypes::Return(r) => {
                                        return Ok(DTypes::Return(r));
                                    }
                                    DTypes::keyword(k) => {
                                        if k == "CONTINUE" {
                                            continue_ = true;
                                            break;
                                        }
                                    }
                                    _ => (),
                                }
                            }
                            if continue_ {
                                continue;
                            }
                        }
                        _ => panic!("Error: cannot use '{:?}' as a condition", condition),
                    }
                }
                Ok(DTypes::NULL)
            }

            ASTNode::Func(f_node) => {
                let identifier = f_node.identifier;
                let body = f_node.body;
                let args = f_node.args;

                self.func_register.insert(identifier, (args, body));

                Ok(DTypes::NULL)
            }

            ASTNode::FuncCall(fc_node) => {
                if &fc_node.identifier == "print" {
                    for arg in &fc_node.args {
                        let arg_ = self.visit(arg.clone())?;
                        match arg_ {
                            DTypes::boolean(b) => print!("{}", b),
                            DTypes::float(b) => print!("{}", b),
                            DTypes::str(b) => print!("{}", b),
                            _ => print!("{:#?}", arg_),
                        }
                    }
                    println!();
                    return Ok(DTypes::str("".to_owned()));
                }

                if !self.func_register.contains_key(&fc_node.identifier) {
                    return Err(AyError {
                        error_type: ErrorType::RuntimeError,
                        message: format!("Unkown function '{:?}'", fc_node.identifier),
                        line_number: 0,
                        line: "can't show line, im lazy".to_owned(),
                    });
                }

                let func = self.func_register.get(&fc_node.identifier).unwrap().clone();

                if fc_node.args.is_empty() {
                    for node in self
                        .func_register
                        .get(&fc_node.identifier)
                        .unwrap()
                        .clone()
                        .1
                    {
                        match self.visit(node.clone())? {
                            DTypes::Return(r) => return Ok(*r),
                            _ => (),
                        }
                    }
                    return Ok(DTypes::NULL);
                }

                if &fc_node.args.len() != &func.0.len() {
                    return Err(AyError {
                        error_type: ErrorType::RuntimeError,
                        message: format!(
                            "function call '{:?}()' missing arguments or has more arguments than expected.",
                            fc_node.identifier
                        ),
                        line_number: 0,
                        line: "can't show line, im lazy".to_owned(),
                    });
                }

                let args = func.0.clone();
                let mut i: usize = 0;

                for arg in args.clone() {
                    let value = self.visit(fc_node.args[i].clone())?;

                    self.var_list.insert(arg.clone(), value);
                    i += 1;
                }

                for node in func.1 {
                    match self.visit(node)? {
                        DTypes::Return(r) => {
                            return Ok(*r);
                        }
                        _ => (),
                    }
                }

                for arg in args {
                    self.var_list.remove(&arg.clone());
                }

                Ok(DTypes::NULL)
            }

            ASTNode::Return(r_node) => {
                if r_node.expr.is_some() {
                    return Ok(DTypes::Return(Box::new(self.visit(*r_node.expr.unwrap())?)));
                }
                Ok(DTypes::NULL)
            } // _ => {
              //     return Err(AyError {
              //         error_type: ErrorType::RuntimeError,
              //         message: format!("SUPER ERROR: UNKOWN NODE '{:?}'", node),
              //         line_number: 0,
              //         line: "can't show line, im lazy".to_owned(),
              //     });
              // }
        }
    }
}

fn main() {
    // let args: Vec<String> = env::args().collect();
    // let program_name = args[1].clone();
    let content: Result<String, std::io::Error> = fs::read_to_string("file.ayl");

    let code = match content {
        Ok(code) => code,
        Err(err) => {
            println!("Error reading file: {}", err);
            return;
        }
    };

    if code.trim().is_empty() {
        return;
    }

    let lexed_code = match lexer(&code) {
        Ok(o) => o,
        Err(e) => {
            render_error(e);
            return;
        }
    };

    if lexed_code.is_empty() {
        return;
    }
    let current_token = Some(lexed_code[0].clone());

    let mut parser = Parser {
        tokens: lexed_code,
        index: 0,
        current_token: current_token,
    };
    let mut interpreter = Interpreter {
        var_list: HashMap::new(),
        func_register: HashMap::new(),
    };

    let parsed_code_vec = parser.parse();

    // println!("{:?}", parsed_code_vec);

    let code = match parsed_code_vec {
        Ok(o) => o,
        Err(e) => {
            render_error(e);
            return;
        }
    };

    for node in code {
        match interpreter.visit(node) {
            Ok(o) => o,
            Err(e) => {
                render_error(e);
                return;
            }
        };
    }
}
