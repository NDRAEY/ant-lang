use std::sync::Arc;

use miette::NamedSource;

use crate::{lex::Lexer, parse::Parser};

pub mod lex;
pub mod parse;

fn main() {
    let source = r#"
#use "io.ant";

main :: || {
    greetings := .[
    "Hello, Sailor!",
    "Hola, Marinero!",
    "Привет, Моряк!",
    "Прывітанне, марак!",
    "Привіт, моряку",
    "Hallo, Seemann!",
    "やあ、船乗りさん"
    ];
    for i := 0; i < greetings.len; i += 1 {
    println("Hello, world!");
    }
}
"#;

    let file = Arc::new(NamedSource::new("test", source.to_owned()));
    let lexer = Lexer::new(file.clone(), source);
    let mut parser = Parser::new(file, lexer).unwrap();
    let result = parser.program();
    match result {
        Ok(program) => println!("{program:#?}"),
        Err(error) => {
            let report: miette::Report = error.into();
            println!("{report:?}");
        }
    }
}
