use crate::tokens::{Token, TokenType};
use std::fmt;

// ##########
//   NODES
// ##########

// AST Node

#[derive(Debug, Clone)]
pub enum ASTNode {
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
pub struct StringNode {
    pub value: Option<String>,
}

// BoolNode
#[derive(Debug, Clone)]
pub struct BoolNode {
    pub token: Token,
}

// NumberNode
#[derive(Clone, Debug)]
pub struct NumberNode {
    pub token: Token,
}

impl fmt::Display for NumberNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Type: 'NumberNode' Number: '{}'", self.token)
    }
}

// BinOpNode
#[derive(Debug, Clone)]
pub struct BinOpNode {
    pub left_node: Box<ASTNode>,
    pub op: TokenType,
    pub right_node: Box<ASTNode>,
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
pub struct UnaryOpNode {
    pub operand: Box<ASTNode>,
    pub op: TokenType,
}

// VariableDeclareationNode
#[derive(Debug, Clone)]
pub struct VariableDeclareationNode {
    pub var_name: String,
    pub value: Box<ASTNode>,
}

// Identifier
#[derive(Debug, Clone)]
pub struct Identifier {
    pub name: String,
}

// CompOpNode
#[derive(Debug, Clone)]
pub struct CompOpNode {
    pub left: Box<ASTNode>,
    pub op: TokenType,
    pub right: Box<ASTNode>,
}

// IfNode
#[derive(Debug, Clone)]
pub struct IfNode {
    pub condition: Box<Option<ASTNode>>,
    pub body: Vec<ASTNode>,
    pub else_body: Option<Vec<ASTNode>>,
}

// LadderNode
#[derive(Debug, Clone)]
pub struct LadderNode {
    pub ladder_list: Vec<(ASTNode, Vec<ASTNode>)>,
}

// SingleKeywordNode
#[derive(Debug, Clone)]
pub struct SingleKeywordNode {
    pub val_: String,
}

// WhileNode
#[derive(Debug, Clone)]
pub struct WhileNode {
    pub conditon: Box<ASTNode>,
    pub body: Option<Vec<ASTNode>>,
}

// FuncNode
#[derive(Debug, Clone)]
pub struct FuncNode {
    pub identifier: String,
    pub args: Vec<String>,
    pub body: Vec<ASTNode>,
}

// FuncCallNode
#[derive(Debug, Clone)]
pub struct FuncCallNode {
    pub identifier: String,
    pub args: Vec<ASTNode>,
}

// ReturnNode
#[derive(Debug, Clone)]
pub struct ReturnNode {
    pub expr: Option<Box<ASTNode>>,
}
