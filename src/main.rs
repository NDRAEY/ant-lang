use std::{fs, path::PathBuf, str::FromStr, sync::Arc};

use miette::NamedSource;

use crate::{
    ctxt::{CompileCtxt, CompileInput},
    lex::Lexer,
    parse::Parser,
};

pub mod ctxt;
pub mod lex;
pub mod parse;
pub mod resolve;
pub mod tycheck;
pub mod util;

fn main() {
    let source = fs::read_to_string(PathBuf::from_str("tests/parser/test.ant").unwrap()).unwrap();

    let mut ctxt = CompileCtxt::new(CompileInput {
        files: vec![PathBuf::from_str("/home/vyacheslav/ant/tests/parser/test.ant").unwrap()],
        linker_flags: vec![],
    });
    match ctxt.compile() {
        Ok(hir) => println!("{hir:#?}"),
        Err(err) => {
            let report: miette::Report = err.into();
            println!("{report:?}");
        }
    }
}
