use crate::error_stuf::{AyError, ErrorType, render_error};
use crate::tokens::{Token, TokenType};
use crate::lexer::{lexer};
use crate::nodes::*;

// ###########
//   PARSER
// ###########
pub struct Parser {
    pub tokens: Vec<Token>,
    pub index: usize,
    pub current_token: Option<Token>,
}

impl Parser {
    pub fn parse(&mut self) -> Result<Vec<ASTNode>, AyError> {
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
