use crate::{BinExpr, Statement, TokenOperation};
use anyhow::{bail, Result};
use either::{Either, Left, Right};
use crate::token::{Token, TokenType};

pub fn statements_to_c(stmts: &mut Vec<Statement>) -> Result<String> {
    let mut out = String::new();

    let mut stmts = stmts.iter_mut().peekable();
    while let Some(stmt) = stmts.next() {
        match stmt.expr {
            Left(ref expr) => {
                match expr.val {
                    Left(ref t) => {
                        match t.tok_type {
                            TokenType::RETURN => {
                                let ret_val = match &stmts.next().unwrap().expr {
                                    Left(expr) => match &expr.val {
                                        Left(token) => &token.val,

                                        Right(bin_expr) => &gen_bin_expr(bin_expr)?.val,
                                    },
                                    Right(_) => bail!("Expected a return expression"),
                                };

                                out.push_str(&format!("return {};", ret_val));
                            }

                            TokenType::INT_LIT => {
                                match expr.val {
                                    Left(ref t) => {
                                        out.push_str(&format!("{} {} = {};", TokenType::INT.as_str(), stmt.identifier.as_ref().unwrap().clone(), t.val.clone()));
                                    }

                                    Right(ref lit_expr) => {
                                        let t = gen_bin_expr(lit_expr)?;
                                        out.push_str(&format!("{} {} = {};", TokenType::INT.as_str(), stmt.identifier.as_ref().unwrap().clone(), t.val.clone()));
                                    }
                                }
                            }

                            _ => todo!("{:?}, {:?}", t.tok_type, stmt),
                        }
                    }

                    Right(ref bin_expr) => {
                        todo!()
                    }
                }
            }

            Right(ref mut func) => {
                // TODO: implement params
                let body = statements_to_c(&mut func.body)?;
                out += &format!("{} {}() {{ {} }}", func.ret_type.as_str(), func.name, body);
            }
        }
    }

    Ok(out)
}

fn gen_bin_expr(bin_expr: &BinExpr) -> Result<Token> {
    let val: Token;
    let lhs: Either<i16, String>;

    let res = match bin_expr.lhs.val {
        Left(ref tok) => {
            val = tok.clone();
            val.val.clone()
        },

        Right(ref lhs_bin_expr) => {
            val = gen_bin_expr(&lhs_bin_expr)?;
            val.val.clone()
        },
    };

    let lhs_int = res.parse::<i16>();
    if lhs_int.is_err() {
        lhs = Right(val.val.clone());
    }

    else {
        lhs = Left(lhs_int?);
    }

    let val: Token;
    let rhs: Either<i16, String>;
    let res = match bin_expr.rhs.val {
        Left(ref tok) => {
            val = tok.clone();
            val.val.clone()
        },

        Right(ref rhs_bin_expr) => {
            val = gen_bin_expr(&rhs_bin_expr)?;
            val.val.clone()
        },
    };

    let rhs_int = res.parse::<i16>();
    if rhs_int.is_err() {
        rhs = Right(val.val.clone());
    }

    else {
        rhs = Left(rhs_int?);
    }

    match bin_expr.operation {
        TokenOperation::Add => {
            match lhs {
                Left(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs + rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs)))
                        }
                    }
                }

                Right(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} + {}", lhs, rhs)))
                        }
                    }
                }
            }
        }

        TokenOperation::Subtract => {
            match lhs {
                Left(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs - rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs)))
                        }
                    }
                }

                Right(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} - {}", lhs, rhs)))
                        }
                    }
                }
            }
        }

        TokenOperation::Multiply => {
            match lhs {
                Left(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs * rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs)))
                        }
                    }
                }

                Right(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} * {}", lhs, rhs)))
                        }
                    }
                }
            }
        }

        TokenOperation::Divide => {
            match lhs {
                Left(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{}", lhs / rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs)))
                        }
                    }
                }

                Right(lhs) => {
                    match rhs {
                        Left(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs)))
                        }

                        Right(rhs) => {
                            Ok(Token::new(TokenType::INT_LIT, format!("{} / {}", lhs, rhs)))
                        }
                    }
                }
            }
        }

        _ => todo!("Operation not implemented")
    }
}