//! Provides types for performing lexical analysis on LC-3 assembly code.

use std::iter::Peekable;
use std::str::Chars;

/// [`Lexer`] is an iterator that lazily performs lexcal analyzis on LC-3 assembly code, yielding
/// either a [`Token`] or an [`Error`] for each element. It can be constructed from a [`&str`].
pub struct Lexer<'a> {
    iter: Peekable<Chars<'a>>,
    line: usize,
}

/// Represents a lexical token in LC-3 assymbly code.
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Comma,
    Int(String),
    Ident(String),
    NewLine,
}

/// Represents an error that occurred during lexical analysis.
#[derive(Debug, PartialEq)]
pub enum Error {
    IllegalChar(char),
}

/// [`Located`] wraps a value of any type `T` and associates it with a line number.
#[derive(Debug, PartialEq, Clone)]
pub struct Located<T> {
    pub value: T,
    pub line: usize,
}

impl<'a> Lexer<'a> {
    /// Creates a new [`Lexer`] that operates on the given input string slice.  
    pub fn new(input: &'a str) -> Self {
        Lexer {
            iter: input.chars().peekable(),
            line: 1,
        }
    }

    fn with_loc<T>(&self, value: T) -> Located<T> {
        Located {
            value,
            line: self.line,
        }
    }

    /// Parses an integer literal, continuing from the given `lexeme`.
    fn parse_int(self: &mut Self, mut lexeme: String) -> Token {
        if let Some(c) = self.iter.peek()
            && c.is_digit(10)
        {
            // Append the peeked `c` to the lexeme, consume it, and continue parsing.
            lexeme.push(*c);
            self.iter.next();
            self.parse_int(lexeme)
        } else {
            Token::Int(lexeme)
        }
    }

    /// Parses an identifier, continuing from the given `lexeme`.
    ///
    /// Identifiers start with an alpabetic character or underscore. Subsequent characters may
    /// include alpanumeric characters and underscores. Whether the first character satisfies the
    /// starting rule should be enforced by the caller.
    fn parse_ident(self: &mut Self, mut lexeme: String) -> Token {
        if let Some(c) = self.iter.peek()
            && (c.is_alphanumeric() || *c == '_')
        {
            // Append the peeked `c` to the lexeme, consume it, and continue parsing.
            lexeme.push(*c);
            self.iter.next();
            self.parse_ident(lexeme)
        } else {
            // The iterator is empty, or the next character is not valid for an identifier.
            Token::Ident(lexeme)
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Located<Result<Token, Error>>;

    /// Returns the next `Token` from the input, or an `Error` if lexing failed.
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().and_then(|c| match c {
            ',' => Some(self.with_loc(Ok(Token::Comma))),
            '\n' => {
                self.line += 1;
                Some(self.with_loc(Ok(Token::NewLine)))
            }
            c if c.is_digit(10) => {
                let token = self.parse_int(c.to_string());
                Some(self.with_loc(Ok(token)))
            },
            c if c.is_alphanumeric() || c == '_' => {
                let token = self.parse_ident(c.to_string());
                Some(self.with_loc(Ok(token)))
            }
            c if c.is_whitespace() => self.next(),
            c => Some(self.with_loc(Err(Error::IllegalChar(c)))),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int() {
        let mut lexer = Lexer::new("10");
        let result_with_loc = lexer.next().unwrap();
        let token = result_with_loc.value.unwrap();
        assert_eq!(token, Token::Int(String::from("10")));
    }

    #[test]
    fn test_ident() {
        let mut lexer = Lexer::new("add");
        let result_with_loc = lexer.next().unwrap();
        let token = result_with_loc.value.unwrap();
        assert_eq!(token, Token::Ident(String::from("add")));
    }

    #[test]
    fn test_ignore_whitespace() {
        let mut lexer = Lexer::new(" add");
        let result_with_loc = lexer.next().unwrap();
        let token = result_with_loc.value.unwrap();
        assert_eq!(token, Token::Ident(String::from("add")));
    }
}
