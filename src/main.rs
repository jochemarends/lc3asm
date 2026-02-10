mod lc3asm;
use lc3asm::lexer::Lexer;
// use lc3::parser::Parser;

fn main() {
    let (_tokens, errors): (Vec<_>, Vec<_>) =
        Lexer::new("add, R1, 72, 73")
            .map(|located| located.value)
            .partition(|x| matches!(x, Ok(_)));

    if !errors.is_empty() {
        errors.into_iter().for_each(|error| println!("{:?}", error));
    } else {
        println!("hey")
        // let parser = Parser::new(tokens.into_iter().map(Result::unwrap).collect::<Vec<_>>().into_iter());
        // parser.for_each(|token| println!("{:?}", token));
    }
}
