use crate::error_stuf::{AyError, ErrorType};
use crate::tokens::{TokenType};
use crate::nodes::*;
use std::collections::HashMap;
// use std::env;



// ############
// Interpreter
// ############
pub struct Interpreter {
    pub var_list: HashMap<String, DTypes>,
    pub func_register: HashMap<String, (Vec<String>, Vec<ASTNode>)>,
}

#[derive(Debug, Clone)]
pub enum DTypes {
    NULL,
    float(f64),
    str(String),
    boolean(bool),
    keyword(String),
    Return(Box<DTypes>),
}

pub fn to_bool(s: String) -> bool {
    if s == "true" {
        return true;
    } else if s == "false" {
        return false;
    } else {
        panic!("to_bool: Error: expected \"true\" or \"false\".")
    }
}

impl Interpreter {
    pub fn visit(&mut self, node: ASTNode) -> Result<DTypes, AyError> {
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
