use anyhow::anyhow;
use either::Either;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use crate::token::{DataType, Token, TokenType};

pub mod token;
pub mod parser;
pub mod code_generator;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TokenOperation {
    NONE,
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone)]
pub struct BinExpr {
    pub lhs: Box<Expr>,
    pub rhs: Box<Expr>,

    pub operation: TokenOperation,
}
impl BinExpr {
    pub fn empty() -> Self {
        Self {
            lhs: Box::new(Expr::new_token(Token::new(TokenType::NONE, String::new()))),
            rhs: Box::new(Expr::new_token(Token::new(TokenType::NONE, String::new()))),
            operation: TokenOperation::NONE,
        }
    }
}

pub fn get_precedence(tok: TokenType) -> anyhow::Result<u8> {
    match tok {
        TokenType::MINUS | TokenType::PLUS => {
            Ok(0)
        }

        TokenType::FORWARD_SLASH | TokenType::ASTERIX => {
            Ok(1)
        }

        _ => Err(anyhow!("Invalid token {:?}", tok))
    }
}

// #[derive(Debug, Clone)]
// pub struct Expr {
//     pub val: Either<Token, BinExpr>,
// }
#[derive(Debug, Clone, Copy)]
pub enum ExprType {
    Token,
    BinExpr,
    Statement,
}

pub union ExprU {
    pub tok_val: ManuallyDrop<Token>,
    pub bin_expr_val: ManuallyDrop<BinExpr>,
    pub stmt_val: ManuallyDrop<Rc<Statement>>,
}

pub struct Expr {
    pub variant: ExprType,
    pub data: ExprU,
}

impl Expr {
    pub fn new_token(tok: Token) -> Self {
        let mut e = Expr {
            variant: ExprType::Token,
            data: unsafe { std::mem::zeroed() },
        };
        unsafe { e.data.tok_val = ManuallyDrop::new(tok); }
        e
    }

    pub fn new_bin_expr(expr: BinExpr) -> Self {
        let mut e = Expr {
            variant: ExprType::BinExpr,
            data: unsafe { std::mem::zeroed() },
        };
        unsafe { e.data.bin_expr_val = ManuallyDrop::new(expr); }
        e
    }

    pub fn new_statement(stmt: Statement) -> Self {
        let mut e = Expr {
            variant: ExprType::Statement,
            data: unsafe { std::mem::zeroed() },
        };
        unsafe { e.data.stmt_val = ManuallyDrop::new(Rc::from(stmt)); }
        e
    }
    pub fn as_token(&self) -> &Token {
        assert!(matches!(self.variant, ExprType::Token));
        unsafe { &self.data.tok_val }
    }

    pub fn as_bin_expr(&self) -> &BinExpr {
        assert!(matches!(self.variant, ExprType::BinExpr));
        unsafe { &*self.data.bin_expr_val }
    }

    pub fn as_statement(&self) -> &Statement {
        assert!(matches!(self.variant, ExprType::Statement));
        unsafe { &*self.data.stmt_val }
    }

    pub fn set_token(&mut self, tok: Token) {
        unsafe {
            // drop old if it was a non-Copy variant
            match self.variant {
                ExprType::BinExpr => ManuallyDrop::drop(&mut self.data.bin_expr_val),
                ExprType::Statement => ManuallyDrop::drop(&mut self.data.stmt_val),
                ExprType::Token =>  ManuallyDrop::drop(&mut self.data.tok_val)
            }
        }
        self.variant = ExprType::Token;
        unsafe { self.data.tok_val = ManuallyDrop::new(tok); }
    }

    pub fn set_bin_expr(&mut self, e: BinExpr) {
        unsafe {
            match self.variant {
                ExprType::Statement => ManuallyDrop::drop(&mut self.data.stmt_val),
                _ => {}
            }
        }
        self.variant = ExprType::BinExpr;
        unsafe { self.data.bin_expr_val = ManuallyDrop::new(e); }
    }

    pub fn set_statement(&mut self, stmt: Statement) {
        unsafe {
            match self.variant {
                ExprType::BinExpr => ManuallyDrop::drop(&mut self.data.bin_expr_val),
                _ => {}
            }
        }

        self.variant = ExprType::Statement;
        unsafe { self.data.stmt_val = ManuallyDrop::new(Rc::from(stmt)); }
    }
}

impl Drop for Expr {
    fn drop(&mut self) {
        unsafe {
            match self.variant {
                ExprType::BinExpr => ManuallyDrop::drop(&mut self.data.bin_expr_val),
                ExprType::Statement => ManuallyDrop::drop(&mut self.data.stmt_val),
                ExprType::Token => ManuallyDrop::drop(&mut self.data.tok_val),
            }
        }
    }
}
impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.variant {
            ExprType::Token => write!(f, "Expr(Token({:?})", unsafe { &self.data.tok_val }),
            ExprType::BinExpr => write!(f, "Expr(BinExpr({:?})", unsafe { &*self.data.bin_expr_val }),
            ExprType::Statement => write!(f, "Expr(Statement({:?})", unsafe { &**self.data.stmt_val }),
        }
    }
}

impl Clone for Expr {
    fn clone(&self) -> Self {
        match self.variant {
            ExprType::Token => {
                let tok = self.as_token().clone();
                let mut e = Expr {
                    variant: ExprType::Token,
                    data: unsafe { std::mem::zeroed() },
                };
                unsafe { e.data.tok_val = ManuallyDrop::new(tok); }
                e
            }

            ExprType::BinExpr => {
                let bin = unsafe { &*self.data.bin_expr_val }.clone();
                let mut e = Expr { variant: ExprType::BinExpr, data: unsafe { std::mem::zeroed() } };
                unsafe { e.data.bin_expr_val = ManuallyDrop::new(bin); }
                e
            }

            ExprType::Statement => {
                let stmt = unsafe { &**self.data.stmt_val }.clone();
                let mut e = Expr { variant: ExprType::Statement, data: unsafe { std::mem::zeroed() } };
                unsafe { e.data.stmt_val = ManuallyDrop::new(Rc::from(stmt.clone())); }
                e
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum StatementType {
    INT_LIT,
    IDENTIFIER,
    FUNCTION,
    ASSIGN,
    RETURN,
    FUNC_CALL,
}

#[derive(Debug, Clone)]
pub struct Statement {
    pub expr: Either<Rc<Expr>, Rc<Function>>,
    pub identifier: Option<String>,
    pub stmt_type: StatementType,
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub data_type: DataType,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub ret_type: Option<DataType>,
    pub params: Option<Vec<Parameter>>,
    pub args: Option<Vec<Expr>>,
    pub body: Option<Vec<Statement>>,
}
