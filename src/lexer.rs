// #############
//     LEXER
// #############
use crate::error_stuf::{AyError, ErrorType, render_error};
use crate::tokens::{Token, TokenType};

pub fn lexer(code: &str) -> Result<Vec<Token>, AyError> {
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
