use std::rc::Rc;
use crate::token::{Consume, DataType, Next, Token, TokenType};
use crate::{get_precedence, BinExpr, Expr, Function, Statement, StatementType, TokenOperation, ExprType};
use anyhow::{anyhow, bail, Result};
use either::{Either, Left, Right};

pub struct Parser {
    pub tokens: Vec<Token>,
}

impl Parser {
    fn term_parse(&mut self) -> Result<Token> {
        let tok = self.tokens.consume();
        match tok.tok_type {
            TokenType::INT_LIT | TokenType::IDENTIFIER => Ok(tok),

            TokenType::OPEN_BRACKET => {
                let expr = self.expr_parse(0);
                if expr.is_err() {
                    bail!("Expression expected")
                }

                Ok(expr?.as_token().clone())
            }

            TokenType::EQUALS => {
                let next = self.tokens.consume();
                match next.tok_type {
                    TokenType::INT_LIT | TokenType::IDENTIFIER => Ok(next),

                    _ => bail!("Expression expected"),
                }
            }

            _ => {
                bail!("Invalid token {:?}", tok);
            }
        }
    }

    fn expr_parse(&mut self, min_prec: u8) -> Result<Rc<Expr>> {
        let lhs = self.term_parse().map_err(|e| anyhow!("{}", e))?;
        let mut expr_lhs = Expr::new_token(lhs);

        loop {
            let curr = self.tokens.next().ok_or(anyhow!("Unexpected EOF"))?;
            match curr.tok_type {
                TokenType::SEMI_COLON => return Ok(Rc::from(expr_lhs)), // end of stmt
                TokenType::OPEN_BRACKET => { // fn call
                    self.tokens.consume();

                    let mut param_calls: Vec<Token> = Vec::new();
                    while self.tokens.next().unwrap().tok_type != TokenType::CLOSE_BRACKET {
                        if self.tokens.next().unwrap().tok_type == TokenType::COMMA {
                            self.tokens.consume();
                        }

                        param_calls.push(self.tokens.consume());
                    }

                    self.tokens.consume();
                    if self.tokens.next().unwrap().tok_type != TokenType::SEMI_COLON {
                        panic!("Expected semi colon");
                    }

                    // expr_lhs = identifier
                    let mut expr: Expr = Expr::new_token(Token::new(TokenType::NONE, String::from("")));
                    expr.set_statement(Statement {
                        expr: Right(Rc::from(Function {
                            name: expr_lhs.as_token().val.clone(),
                            params: Some(param_calls),
                            ret_type: DataType::INT,
                            body: None,
                        })),
                        identifier: None,
                        stmt_type: StatementType::RETURN,
                    });

                    return Ok(Rc::from(expr))
                }

                TokenType::CLOSE_BRACKET => {
                    todo!()
                }

                _ => {

                }
            }

            if curr.tok_type == TokenType::SEMI_COLON
            /* for functions */
            {
                return Ok(Rc::from(expr_lhs));
            }

            let prec = get_precedence(curr.tok_type)?;
            if prec < min_prec {
                break;
            }

            let expr = match self.tokens.consume().tok_type {
                TokenType::PLUS => BinExpr {
                    lhs: Box::new(Expr::new_token(expr_lhs.as_token().clone())),
                    rhs: Box::new(Expr::new_token(self.expr_parse(0)?.as_token().clone())),

                    operation: TokenOperation::Add,
                },

                TokenType::MINUS => BinExpr {
                    lhs: Box::new(Expr::new_token(expr_lhs.as_token().clone())),
                    rhs: Box::new(Expr::new_token(self.expr_parse(0)?.as_token().clone())),

                    operation: TokenOperation::Subtract,
                },

                TokenType::FORWARD_SLASH => BinExpr {
                    lhs: Box::new(Expr::new_token(expr_lhs.as_token().clone())),
                    rhs: Box::new(Expr::new_token(self.expr_parse(0)?.as_token().clone())),

                    operation: TokenOperation::Divide,
                },

                TokenType::ASTERIX => BinExpr {
                    lhs: Box::new(Expr::new_token(expr_lhs.as_token().clone())),
                    rhs: Box::new(Expr::new_token(self.expr_parse(0)?.as_token().clone())),

                    operation: TokenOperation::Multiply,
                },

                // TokenType::SEMI_COLON => {
                //     BinExpr {
                //         lhs: Box::new(Expr {
                //             val: expr_lhs.val
                //         }),
                //
                //         rhs: Box::new(Expr {
                //             val: Left(Token::new(TokenType::NONE, String::new()))
                //         }),
                //
                //         operation: TokenOperation::NONE
                //     }
                // }
                _ => bail!("Invalid expression"),
            };

            expr_lhs.set_bin_expr(expr);
        }

        Ok(Rc::from(expr_lhs))
    }

    fn statement_parse(&mut self) -> Result<Statement> {
        let tok = self.tokens.consume();
        match tok.tok_type {
            TokenType::FUNCTION => {
                let ret_type = self.tokens.consume();
                if ret_type.tok_type != TokenType::INT {
                    // TODO: Add more return types
                    bail!("Invalid return type")
                }

                let ret_type = match ret_type.tok_type {
                    TokenType::INT => DataType::INT,
                    _ => bail!("Invalid return type"),
                };

                let name = self.tokens.consume();
                if name.tok_type != TokenType::IDENTIFIER {
                    bail!("Invalid identifier")
                }

                if self.tokens.consume().tok_type != TokenType::OPEN_BRACKET {
                    bail!("Expected opening bracket")
                }

                let mut params: Vec<Token> = Vec::new();
                loop {
                    if self.tokens.next().unwrap().tok_type == TokenType::CLOSE_BRACKET {
                        self.tokens.consume();
                        break;
                    }

                    let param_type = self.tokens.consume();
                    if param_type.tok_type != TokenType::INT {
                        bail!("Invalid parameter type")
                    }

                    let param_name = self.tokens.consume();
                    if param_name.tok_type != TokenType::IDENTIFIER {
                        bail!("Invalid identifier")
                    }

                    if self.tokens.next().unwrap().tok_type == TokenType::CLOSE_BRACKET {
                        params.push(Token::new(TokenType::IDENTIFIER, param_name.val.clone()));
                        self.tokens.consume();
                        break;
                    }

                    if self.tokens.next().unwrap().tok_type != TokenType::COMMA {
                        bail!("Expected comma")
                    }

                    params.push(Token::new(TokenType::INT_LIT, param_name.val.clone()));
                    self.tokens.consume();
                }

                if self.tokens.consume().tok_type != TokenType::OPEN_CURLY_BRACKET {
                    bail!("Invalid curly bracket placement")
                }

                let mut tok = self.tokens.consume();
                let mut body: Vec<Statement> = Vec::new();

                while tok.tok_type != TokenType::RETURN {
                    match tok.tok_type {
                        TokenType::IDENTIFIER => {
                            let id_name = tok.val.clone();
                            if self.tokens.consume().tok_type != TokenType::EQUALS {
                                bail!("Expected equal sign")
                            }

                            let var_expr = self.expr_parse(0).map_err(|e| anyhow!("{}", e))?;
                            let next = self.tokens.consume();
                            match next.tok_type {
                                TokenType::SEMI_COLON => {
                                    body.push(Statement {
                                        expr: Left(Rc::from(var_expr)),
                                        identifier: Some(id_name),
                                        stmt_type: StatementType::ASSIGN,
                                    });
                                }

                                TokenType::OPEN_BRACKET => {
                                    // function call
                                    let mut toks: Vec<Token> = Vec::new();
                                    while self.tokens.next().unwrap().tok_type
                                        != TokenType::CLOSE_BRACKET
                                    {
                                        toks.push(self.tokens.consume())
                                    }

                                    let mut params: Vec<Token> = Vec::new();

                                    let mut toks = toks.iter_mut().peekable();
                                    while let Some(mut tok) = toks.next() {
                                        if tok.tok_type == TokenType::COMMA {
                                            tok = toks.next().unwrap();
                                        }

                                        if tok.tok_type != TokenType::INT_LIT {
                                            bail!("Invalid token type")
                                        }

                                        params.push(tok.clone());
                                    }

                                    if self.tokens.consume().tok_type != TokenType::CLOSE_BRACKET {
                                        bail!("Expected close bracket")
                                    }

                                    if self.tokens.consume().tok_type != TokenType::SEMI_COLON {
                                        bail!("Expected semicolon")
                                    }

                                    body.push(Statement {
                                        expr: Right(Rc::from(Function {
                                            name: var_expr.as_token().val.clone(),
                                            params: Some(params),
                                            ret_type: DataType::INT,
                                            body: None,
                                        })),

                                        identifier: Some(id_name),
                                        stmt_type: StatementType::ASSIGN,
                                    })
                                }

                                _ => bail!("Expected ; or function call, got token: {:?}. {:?}", next, self.tokens),
                            }
                        }

                        _ => bail!("Unexpected token {:?}", tok),
                    }

                    tok = self.tokens.consume();
                }

                let ret_expr = self.expr_parse(0).map_err(|e| anyhow!("{}", e))?;
                while self
                    .tokens
                    .next()
                    .is_some_and(|next| next.tok_type != TokenType::SEMI_COLON)
                {
                    self.tokens.consume();
                }

                self.tokens.consume();

                if self.tokens.consume().tok_type != TokenType::CLOSE_CURLY_BRACKET {
                    bail!("expected closing curly bracket")
                }

                match ret_expr.variant {
                    ExprType::Token => match tok.tok_type {
                        TokenType::IDENTIFIER => body.push(Statement {
                            expr: Left(Rc::from(ret_expr.clone())),
                            identifier: Some(ret_expr.as_token().val.clone()),
                            stmt_type: StatementType::IDENTIFIER,
                        }),

                        TokenType::INT_LIT => {
                            body.push(Statement {
                                expr: Left(Rc::from(ret_expr)),
                                identifier: None,
                                stmt_type: StatementType::INT_LIT,
                            });
                        }

                        _ => bail!("Invalid literal"),
                    },

                    ExprType::BinExpr => body.push(Statement {
                        expr: Left(Rc::from(ret_expr)),
                        identifier: None,
                        stmt_type: StatementType::RETURN,
                    }),

                    ExprType::Statement => {
                        body.push(ret_expr.as_statement().clone())
                    }

                    _ => {
                        panic!("Didnt expect ExprType")
                    }
                }

                Ok(Statement {
                    expr: Right(Rc::from(Function {
                        name: name.val,
                        ret_type,
                        params: Some(params),
                        body: Some(body),
                    })),

                    identifier: None,
                    stmt_type: StatementType::FUNCTION,
                })
            }

            _ => bail!("Invalid expression"),
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>> {
        let mut stmts: Vec<Statement> = Vec::new();
        while self.tokens.next().is_some() {
            stmts.push(self.statement_parse().map_err(|e| anyhow!("{}", e))?);
        }

        Ok(stmts)
    }
}
