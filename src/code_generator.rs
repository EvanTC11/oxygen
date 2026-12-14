use std::rc::Rc;
use crate::token::{Token, TokenType};
use crate::{BinExpr, Expr, ExprType, Function, Statement, StatementType, TokenOperation};
use anyhow::{bail, Result};
use either::{Either, Left, Right};

pub fn statements_to_c(stmts: &mut Vec<Statement>) -> Result<String> {
    let mut out = String::new();

    for stmt in stmts.iter_mut() {
        match stmt.stmt_type {
            StatementType::FUNCTION => {
                let func = match &mut stmt.expr {
                    Right(func) => func,
                    Left(_) => bail!("Expected function definition"),
                };

                let body = statements_to_c(func.body.clone().as_mut().unwrap())?;
                let params = func
                    .params
                    .as_ref()
                    .map(|params| {
                        params
                            .iter()
                            .map(|param| format!("{} {}", TokenType::INT.as_str(), param.val))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();

                out.push_str(&format!(
                    "{} {}({}) {{ {} }}",
                    func.ret_type.as_str(),
                    func.name,
                    params,
                    body
                ));
            }

            StatementType::ASSIGN => match &stmt.expr {
                Left(expr) => {
                    let identifier = stmt
                        .identifier
                        .as_deref()
                        .ok_or_else(|| anyhow::anyhow!("Assignment is missing an identifier"))?;
                    let value = expr_to_c(expr)?;
                    out.push_str(&format!("int {} = {};", identifier, value));
                }
                Right(func) => {
                    out.push_str(&format!("int {} = {}", stmt.identifier.as_deref().unwrap(), &function_call_to_c(func)))
                },
            },

            StatementType::RETURN => {
                 match &stmt.expr {
                    Left(expr) =>
                        out.push_str(&format!("return {};", expr_to_c(expr)?)),

                    Right(func) => { // TODO: This is ambiguous, fix!
                        out.push_str(&format!("return {};", function_call_to_c(func)));
                    }

                     _ => panic!("Expected to return an expression")
                };
            }

            _ => {
                bail!("Invalid expression")
            }
        }
    }

    Ok(out)
}

fn expr_to_c(expr: &Expr) -> Result<String> {
    match &expr.variant {
        ExprType::Token => Ok(expr.as_token().val.clone()),
        ExprType::BinExpr => Ok(gen_bin_expr(expr.as_bin_expr())?.val),

        ExprType::Statement => {
            match expr.as_statement().stmt_type {
                StatementType::RETURN => {
                    Ok(format!("return {}", function_call_to_c(expr.as_statement().expr.as_ref().unwrap_right())))
                }

                _ => {
                    panic!("Unexpected stmt type: {:?}", expr.as_statement().stmt_type)
                }
            }
        }

        _ => {
            panic!("Unexpected expr type")
        }
    }
}

fn function_call_to_c(func: &Function) -> String {
    let params = func
        .params
        .as_ref()
        .map(|params| {
            params
                .iter()
                .map(|param| param.val.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();

    format!("{}({})", func.name, params)
}

fn gen_bin_expr(bin_expr: &BinExpr) -> Result<Token> {
    let val: Token;
    let lhs: Either<i16, String>;

    let res = match bin_expr.lhs.variant {
        ExprType::Token => {
            val = bin_expr.lhs.as_token().clone();
            val.val.clone()
        }

        ExprType::BinExpr => {
            val = gen_bin_expr(&bin_expr.lhs.as_bin_expr())?;
            val.val.clone()
        }
        _ => {
            panic!("Invalid expr type")
        }
    };

    let lhs_int = res.parse::<i16>();
    if lhs_int.is_err() {
        lhs = Right(val.val.clone());
    } else {
        lhs = Left(lhs_int?);
    }

    let val: Token;
    let rhs: Either<i16, String>;
    let res = match bin_expr.rhs.variant {
        ExprType::Token => {
            val = bin_expr.rhs.as_token().clone();
            val.val.clone()
        }

        ExprType::BinExpr => {
            val = gen_bin_expr(&bin_expr.rhs.as_bin_expr())?;
            val.val.clone()
        }

        _ => {
            panic!("Invalid expr type")
        }
    };

    let rhs_int = res.parse::<i16>();
    if rhs_int.is_err() {
        rhs = Right(val.val.clone());
    } else {
        rhs = Left(rhs_int?);
    }

    match bin_expr.operation {
        TokenOperation::Add => match lhs {
            Left(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs + rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs))),
            },

            Right(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs))),
            },
        },

        TokenOperation::Subtract => match lhs {
            Left(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs - rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs))),
            },

            Right(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs))),
            },
        },

        TokenOperation::Multiply => match lhs {
            Left(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs * rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs))),
            },

            Right(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs))),
            },
        },

        TokenOperation::Divide => match lhs {
            Left(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs / rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs))),
            },

            Right(lhs) => match rhs {
                Left(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs))),

                Right(rhs) => Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs))),
            },
        },

        _ => todo!("Operation not implemented"),
    }
}
