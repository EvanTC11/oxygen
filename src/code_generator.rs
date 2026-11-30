use crate::token::{Token, TokenType};
use crate::{BinExpr, Expr, Function, Statement, StatementType, TokenOperation};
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
                let body = statements_to_c(&mut func.body)?;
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

            StatementType::FUNC_CALL => {
                let func = match &stmt.expr {
                    Right(func) => func,
                    Left(_) => bail!("Expected function call"),
                };
                out.push_str(&function_call_to_c(func));
            }

            StatementType::RETURN | StatementType::INT_LIT | StatementType::IDENTIFIER => {
                let expr = match &stmt.expr {
                    Left(expr) => expr,
                    Right(_) => bail!("Expected return expression"),
                };
                out.push_str(&format!("return {};", expr_to_c(expr)?));
            }
        }
    }

    Ok(out)
}

fn expr_to_c(expr: &Expr) -> Result<String> {
    match &expr.val {
        Left(token) => Ok(token.val.clone()),
        Right(bin_expr) => Ok(gen_bin_expr(bin_expr)?.val),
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

    format!("{}({});", func.name, params)
}

fn gen_bin_expr(bin_expr: &BinExpr) -> Result<Token> {
    let val: Token;
    let lhs: Either<i16, String>;

    let res = match bin_expr.lhs.val {
        Left(ref tok) => {
            val = tok.clone();
            val.val.clone()
        }

        Right(ref lhs_bin_expr) => {
            val = gen_bin_expr(&lhs_bin_expr)?;
            val.val.clone()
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
    let res = match bin_expr.rhs.val {
        Left(ref tok) => {
            val = tok.clone();
            val.val.clone()
        }

        Right(ref rhs_bin_expr) => {
            val = gen_bin_expr(&rhs_bin_expr)?;
            val.val.clone()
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
