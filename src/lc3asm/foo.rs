// use super::lexer::Token;
// use std::iter::Peekable;
// use std::str::FromStr;
//
// #[derive(Debug)]
// pub enum Operand {
//     Integer(i32),
//     Register(u8),
// }
//
// #[derive(Debug)]
// pub struct Instruction {
//     mnemonic: String,
//     operands: Vec<Operand>,
// }
//
// pub struct Parser<T: Iterator<Item = Token>> {
//     iter: Peekable<T>,
// }
//
// #[derive(Debug)]
// pub enum Error {
//     UnexpectedToken { expected: Vec<Token>, got: Token },
//     EndOfInput,
// }
//
// impl<I: Iterator<Item = Token>> Iterator for Parser<I> {
//     type Item =  Result<Instruction, Error>;
//
//     fn next(&mut self) -> Option<Self::Item> {
//         self.next()
//     }
// }
//
// impl<T: Iterator<Item = Token>> Parser<T> {
//     pub fn new(iter: T) -> Self {
//         Parser {
//             iter: iter.peekable(),
//         }
//     }
//
//     fn next(&mut self) -> Option<Result<Instruction, Error>> {
//         self.iter.next().and_then(|token| match token {
//             Token::Ident(lexeme) => Some(self.parse_instruction(&lexeme)),
//             _ => None,
//         })
//     }
//
//     fn parse_instruction(&mut self, mnemonic: &str) -> Result<Instruction, Error> {
//         self.parse_operands().and_then(|operands| {
//             Ok(Instruction {
//                 mnemonic: mnemonic.to_string(),
//                 operands,
//             })
//         })
//     }
//
//     fn parse_operands(&mut self) -> Result<Vec<Operand>, Error> {
//         match self.parse_operand() {
//             Ok(operand) => {
//                 let mut operands = vec![operand];
//
//             }
//         }
//
//         loop {
//             match self.iter.peek() {
//                 Some(token) => match token {
//                     Token::Ident(_) => {
//                         operands.push(token.clone());
//                         self.iter.next();
//                         if let Some(Token::Coma) == self.iter.peek() {
//                             continue;
//                         }
//                     }
//                     _ => Err(Error::UnexpectedToken {
//                         expected: vec![],
//                         got: token.clone(),
//                     }),
//                 },
//                 None => Err(Error::EndOfInput),
//             }
//         }
//     }
//
//     fn parse_operand(&mut self) -> Result<Operand, Error> {
//         match self.iter.peek() {
//             Some(token) => {
//                 Token::Ident(_) => {
//                     Ok(Operand::Register(0))
//                 }
//                 token => Error::UnexpectedToken { expected: vec![], got: token.clone() }
//             },
//             None => Error::EndOfInput,
//         }
//     }
// }
