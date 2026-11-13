use std::{fs, path::PathBuf, str::FromStr, sync::Arc};

use miette::NamedSource;

use crate::{lex::Lexer, parse::Parser};

pub mod lex;
pub mod parse;

fn main() {
    let source = fs::read_to_string(PathBuf::from_str("tests/parser/test.ant").unwrap()).unwrap();

    let file = Arc::new(NamedSource::new("test", source.clone()));
    let lexer = Lexer::new(file.clone(), &source);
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
