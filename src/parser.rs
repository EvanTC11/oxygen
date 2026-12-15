use std::rc::Rc;
use crate::token::{Consume, DataType, Next, Token, TokenType};
use crate::{get_precedence, BinExpr, Expr, Function, Parameter, Statement, StatementType, TokenOperation};
use anyhow::{anyhow, bail, Result};
use either::{Left, Right};

pub struct Parser {
    pub tokens: Vec<Token>,
}

impl Parser {
    fn fn_parse(&mut self) -> Result<Statement> {
        let ret_type = self.tokens.consume();
        let ret_type = DataType::try_from(ret_type.tok_type)
            .map_err(|_| anyhow!("Invalid return type: {:?}", ret_type.tok_type))?;

        let name = self.tokens.consume();
        if name.tok_type != TokenType::IDENTIFIER {
            bail!("Invalid identifier")
        }

        if self.tokens.consume().tok_type != TokenType::OPEN_BRACKET {
            bail!("Expected opening bracket")
        }

        let mut params: Vec<Parameter> = Vec::new();
        loop {
            if self
                .tokens
                .next()
                .is_some_and(|next| next.tok_type == TokenType::CLOSE_BRACKET)
            {
                self.tokens.consume();
                break;
            }

            let param_type_token = self.tokens.consume();
            let param_type = DataType::try_from(param_type_token.tok_type)
                .map_err(|_| anyhow!("Invalid parameter type: {}", param_type_token.val))?;

            let param_name = self.tokens.consume();
            if param_name.tok_type != TokenType::IDENTIFIER {
                bail!("Invalid identifier")
            }

            params.push(Parameter {
                name: param_name.val,
                data_type: param_type,
            });

            match self.tokens.consume().tok_type {
                TokenType::COMMA => {}
                TokenType::CLOSE_BRACKET => break,
                tok_type => bail!("Expected comma or closing parenthesis, got {:?}", tok_type),
            }
        }

        if self.tokens.consume().tok_type != TokenType::OPEN_CURLY_BRACKET {
            bail!("Invalid curly bracket placement")
        }

        let mut tok = self.tokens.consume();
        let mut body: Vec<Statement> = Vec::new();

        while tok.tok_type != TokenType::RETURN {
            match tok.tok_type {
                TokenType::IDENTIFIER => {
                    body.push(self.var_assignment_parse(&tok)?);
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

        body.push(Statement {
            expr: Left(ret_expr),
            identifier: None,
            stmt_type: StatementType::RETURN,
        });

        Ok(Statement {
            expr: Right(Rc::from(Function {
                name: name.val,
                ret_type: Some(ret_type),
                params: Some(params),
                args: None,
                body: Some(body),
            })),

            identifier: None,
            stmt_type: StatementType::FUNCTION,
        })
    }

    fn var_assignment_parse(&mut self, tok: &Token) -> Result<Statement> {
        let id_name = tok.val.clone();
        if self.tokens.consume().tok_type != TokenType::EQUALS {
            bail!("Expected equal sign")
        }

        let var_expr = self.expr_parse(0).map_err(|e| anyhow!("{}", e))?;
        if self.tokens.consume().tok_type != TokenType::SEMI_COLON {
            bail!("Expected semicolon after assignment")
        }

        Ok(Statement {
            expr: Left(var_expr),
            identifier: Some(id_name),
            stmt_type: StatementType::ASSIGN,
        })
    }

    fn primary_parse(&mut self) -> Result<Expr> {
        let tok = self.tokens.consume();
        match tok.tok_type {
            TokenType::INT_LIT => Ok(Expr::new_token(tok)),
            TokenType::IDENTIFIER => {
                if self.tokens.next().is_some_and(|next| next.tok_type == TokenType::OPEN_BRACKET) {
                    self.tokens.consume();
                    self.function_call_parse(tok.val)
                } else {
                    Ok(Expr::new_token(tok))
                }
            }
            TokenType::OPEN_BRACKET => {
                let expr = self.expr_parse(0)?;
                if self.tokens.consume().tok_type != TokenType::CLOSE_BRACKET {
                    bail!("Expected closing parenthesis")
                }
                Ok(expr.as_ref().clone())
            }
            _ => bail!("Expected an expression, got {:?}", tok),
        }
    }

    fn function_call_parse(&mut self, name: String) -> Result<Expr> {
        let mut args = Vec::new();
        if self.tokens.next().is_some_and(|next| next.tok_type == TokenType::CLOSE_BRACKET) {
            self.tokens.consume();
        } else {
            loop {
                let arg = self.expr_parse(0)?;
                args.push(arg.as_ref().clone());

                match self.tokens.consume().tok_type {
                    TokenType::COMMA => {}
                    TokenType::CLOSE_BRACKET => break,
                    tok_type => bail!("Expected comma or closing parenthesis, got {:?}", tok_type),
                }
            }
        }

        Ok(Expr::new_statement(Statement {
            expr: Right(Rc::from(Function {
                name,
                ret_type: None,
                params: None,
                args: Some(args),
                body: None,
            })),
            identifier: None,
            stmt_type: StatementType::FUNC_CALL,
        }))
    }

    fn expr_parse(&mut self, min_prec: u8) -> Result<Rc<Expr>> {
        let mut lhs = self.primary_parse()?;

        loop {
            let Some(next) = self.tokens.next() else { break };
            let (operation, prec) = match next.tok_type {
                TokenType::PLUS => (TokenOperation::Add, get_precedence(next.tok_type)?),
                TokenType::MINUS => (TokenOperation::Subtract, get_precedence(next.tok_type)?),
                TokenType::ASTERIX => (TokenOperation::Multiply, get_precedence(next.tok_type)?),
                TokenType::FORWARD_SLASH => (TokenOperation::Divide, get_precedence(next.tok_type)?),
                _ => break,
            };
            if prec < min_prec {
                break;
            }

            self.tokens.consume();
            let rhs = self.expr_parse(prec + 1)?;
            lhs = Expr::new_bin_expr(BinExpr {
                lhs: Box::new(lhs),
                rhs: Box::new(rhs.as_ref().clone()),
                operation,
            });
        }

        Ok(Rc::from(lhs))
    }

    fn statement_parse(&mut self) -> Result<Statement> {
        let tok = self.tokens.consume();
        match tok.tok_type {
            TokenType::FUNCTION => {
                Ok(self.fn_parse()?)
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
