//! Provides types for coverting tokens into an Abstract Syntax Tree (AST). 

use super::lexer::{Token, Located};
use std::iter::Peekable;

/// Represents an expression in LC-3 assembly code. For now, expressions consist of integers and
/// registers and can be used as operands for instructions or data directives.
#[derive(Debug, PartialEq)]
pub enum Expr {
    Int(i32),
    Register(u8),
}

#[derive(Debug, PartialEq)]
pub enum Error {
    UnexpectedToken(Option<Token>),
    InvalidRegister(String),
}

/// Represents an AST node, which currently consists only of instructions. Instructions are
/// represented by a mnemonic followed by zero or more operands.
#[derive(Debug, PartialEq)]
pub enum Node {
    Instruction(String, Vec<Expr>),
}

/// Iterator decorator that parses a sequence of tokens into an AST.
pub struct Parser<I: Iterator<Item = Located<Token>>> {
    iter: Peekable<I>,
}

impl<I: Iterator<Item = Located<Token>>> Iterator for Parser<I> {
    type Item = Result<Node, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        // If there are remaining tokens, try to parse an instruction.
        if self.iter.peek().is_none() {
            None
        } else {
            Some(self.parse_ix())
        }
    }
}

impl<I: Iterator<Item = Located<Token>>> Parser<I> {
    pub fn new(iter: I) -> Self {
        Parser { iter: iter.peekable() }
    }

    fn parse_ix(&mut self) -> Result<Node, Error> {
        match self.iter.peek().cloned() {
            Some(Located { value: Token::Ident(mnemonic), .. }) => {
                Ok(Node::Instruction(mnemonic, self.parse_operands()?))
            },
            Some(Located { value: token, .. }) => Err(Error::UnexpectedToken(Some(token))),
            _ => Err(Error::UnexpectedToken(None)),
        }
    }

    fn parse_operands(&mut self) -> Result<Vec<Expr>, Error> {
        let mut operands = Vec::new();

        match self.iter.peek() {
            Some(Located { value: Token::Int(_) | Token::Ident(_), .. }) => {
                self.iter.next();
                operands.push(self.parse_operand()?);
            }
            _ => return Ok(operands),
        }

        loop {
            match self.iter.peek() {
                Some(Located { value: Token::Comma, .. }) => {
                    self.iter.next();
                    operands.push(self.parse_operand()?);
                }
                _ => break,
            }
        }

        Ok(operands)
    }

    fn parse_operand(&mut self) -> Result<Expr, Error> {
        if let Some(Located { value: Token::Ident(lexeme), .. }) = self.iter.peek() {
            let lexeme = lexeme.clone();
            self.iter.next();
            parse_register(&lexeme)
        } else if let Some(Located { value: Token::Int(lexeme), .. }) = self.iter.peek() {
            let lexeme = lexeme.clone();
            self.iter.next();
            Ok(Expr::Int(lexeme.parse().unwrap()))
        }
        else {
            let result = self.iter.peek().map(|Located { value: token, .. }| token);
            Err(Error::UnexpectedToken(result.cloned()))
        }
    }
}

fn parse_register(s: &str) -> Result<Expr, Error> {
    if s.starts_with('r') {
        match s[1..].parse::<u8>() {
            Ok(n) if n < 8 => Ok(Expr::Register(n)),
            _ => Err(Error::InvalidRegister(s.to_string())),
        }
    } else {
        Err(Error::InvalidRegister(s.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ix() {
        let tokens = [
            Located { value: Token::Ident("add".to_string()), line: 1 },
            Located { value: Token::Ident("r1".to_string()), line: 1 },
            Located { value: Token::Comma, line: 1 },
            Located { value: Token::Ident("r2".to_string()), line: 1 },
            Located { value: Token::Comma, line: 1 },
            Located { value: Token::Int("10".to_string()), line: 1 },
        ];

        let mut parser = Parser::new(tokens.into_iter());
        let node = parser.next().unwrap().unwrap();

        let ix = Node::Instruction("add".to_string(), vec![
            Expr::Register(1),
            Expr::Register(2),
            Expr::Int(10),
        ]);

        assert_eq!(node, ix);
    }
}
