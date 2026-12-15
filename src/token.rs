use anyhow::{anyhow, Result};
use std::str::FromStr;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, Copy, Clone, PartialEq, Eq, EnumIter)]
pub enum DataType {
    INT,
}

impl FromStr for DataType {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        DataType::iter()
            .find(|data_type| data_type.as_str() == s)
            .ok_or_else(|| anyhow!("Unknown token type {}", s))
    }
}

impl TryFrom<TokenType> for DataType {
    type Error = anyhow::Error;

    fn try_from(token_type: TokenType) -> Result<Self> {
        DataType::iter()
            .find(|data_type| data_type.token_type() == token_type)
            .ok_or_else(|| anyhow!("Token {:?} is not a data type", token_type))
    }
}

impl DataType {
    pub fn token_type(&self) -> TokenType {
        match self {
            DataType::INT => TokenType::INT,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            DataType::INT => "int",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, EnumIter)]
pub enum TokenType {
    NONE,

    FUNCTION,
    RETURN,

    VAR,

    COMMA,

    EQUALS,

    INT,
    INT_LIT,

    SEMI_COLON,

    OPEN_BRACKET,
    CLOSE_BRACKET,

    OPEN_CURLY_BRACKET,
    CLOSE_CURLY_BRACKET,

    IDENTIFIER,

    MINUS,
    PLUS,
    FORWARD_SLASH,
    ASTERIX,
}
impl FromStr for TokenType {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        match s {
            "fn" => Ok(TokenType::FUNCTION),
            "ret" => Ok(TokenType::RETURN),

            "var" => Ok(TokenType::VAR),

            "int" => Ok(TokenType::INT),

            "=" => Ok(TokenType::EQUALS),

            "," => Ok(TokenType::COMMA),

            ";" => Ok(TokenType::SEMI_COLON),

            "(" => Ok(TokenType::OPEN_BRACKET),
            ")" => Ok(TokenType::CLOSE_BRACKET),

            "{" => Ok(TokenType::OPEN_CURLY_BRACKET),
            "}" => Ok(TokenType::CLOSE_CURLY_BRACKET),

            "-" => Ok(TokenType::MINUS),
            "+" => Ok(TokenType::PLUS),
            "*" => Ok(TokenType::ASTERIX),
            "/" => Ok(TokenType::FORWARD_SLASH),

            _ => Err(anyhow!("Unknown token type {}", s)),
        }
    }
}

impl TokenType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenType::FUNCTION => "_",
            TokenType::RETURN => "return",

            TokenType::INT => "int",

            TokenType::EQUALS => "=",

            TokenType::SEMI_COLON => ";",

            TokenType::COMMA => ",",

            TokenType::OPEN_BRACKET => "(",
            TokenType::CLOSE_BRACKET => ")",

            TokenType::OPEN_CURLY_BRACKET => "{",
            TokenType::CLOSE_CURLY_BRACKET => "}",

            _ => "NONE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub tok_type: TokenType,
    pub val: String,
}

impl Token {
    pub fn new(tok_type: TokenType, val: String) -> Self {
        Self { tok_type, val }
    }
}

pub trait Consume {
    type Item;
    fn consume(&mut self) -> Self::Item;
}

pub trait Next {
    type Item;
    fn next(&self) -> Option<Self::Item>;
}

impl<T> Consume for Vec<T> {
    type Item = T;
    fn consume(&mut self) -> T {
        self.remove(0)
    }
}

impl<T: Clone> Next for Vec<T> {
    type Item = T;
    fn next(&self) -> Option<T> {
        self.get(0).clone().cloned()
    }
}

pub fn get_tokens(input: &str) -> Result<Vec<Token>> {
    let mut buf = String::new();
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphabetic() {
            buf.push(c);

            while chars.peek().is_some_and(|next| next.is_alphabetic()) {
                buf.push(chars.next().unwrap());
            }

            match TokenType::from_str(&buf).unwrap_or(TokenType::NONE) {
                TokenType::RETURN => {
                    tokens.push(Token::new(TokenType::RETURN, String::new()));
                }
                TokenType::FUNCTION => {
                    tokens.push(Token::new(TokenType::FUNCTION, String::new()));
                }
                TokenType::INT => {
                    tokens.push(Token::new(TokenType::INT, String::new()));
                }
                TokenType::NONE => {
                    tokens.push(Token::new(TokenType::IDENTIFIER, buf.clone()));
                    buf.clear();
                }

                _ => buf.clear(),
            }

            buf.clear();
        } else if c.is_numeric() {
            buf.push(c);
            while chars.peek().is_some_and(|next| next.is_numeric()) {
                buf.push(chars.next().unwrap());
            }

            tokens.push(Token::new(TokenType::INT_LIT, buf.clone()));
            buf.clear();
        } else if c == '-' {
            let is_unary = tokens.last().is_none_or(|token| {
                matches!(
                    token.tok_type,
                    TokenType::RETURN
                        | TokenType::EQUALS
                        | TokenType::OPEN_BRACKET
                        | TokenType::OPEN_CURLY_BRACKET
                        | TokenType::COMMA
                        | TokenType::SEMI_COLON
                        | TokenType::PLUS
                        | TokenType::MINUS
                        | TokenType::ASTERIX
                        | TokenType::FORWARD_SLASH
                )
            });

            if is_unary
                && chars
                    .peek()
                    .is_some_and(|next| next.is_alphabetic() || next.is_numeric())
            {
                buf.push(c);
                let is_identifier = chars.peek().is_some_and(|next| next.is_alphabetic());
                while chars.peek().is_some_and(|next| {
                    if is_identifier {
                        next.is_alphabetic()
                    } else {
                        next.is_numeric()
                    }
                }) {
                    buf.push(chars.next().unwrap());
                }

                tokens.push(Token::new(TokenType::INT_LIT, buf.clone()));
                buf.clear();
            } else {
                tokens.push(Token::new(TokenType::MINUS, String::new()));
            }
        } else if c.is_whitespace() {
            continue;
        } else {
            for tok in TokenType::iter() {
                let try_tok = TokenType::from_str(c.to_string().as_str());
                if try_tok.is_ok() && try_tok? == tok {
                    tokens.push(Token::new(tok, String::new()));
                    break;
                }
            }
        }
    }

    Ok(tokens)
}
