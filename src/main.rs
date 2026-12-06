use crate::{
    ctxt::{CompileCtxt, CompileInput},
    link::Linker,
};
use std::{path::PathBuf, str::FromStr};

pub mod codegen;
pub mod ctxt;
pub mod lex;
pub mod link;
pub mod parse;
pub mod resolve;
pub mod tycheck;
pub mod util;

fn main() {
    let mut ctxt = CompileCtxt::new(CompileInput {
        files: vec![PathBuf::from_str("/home/vyacheslav/ant/tests/test.ant").unwrap()],
        linker: Linker::Mold,
        linker_flags: vec!["/home/vyacheslav/ant/std/intrinsics.o".to_string()],
    });
    match ctxt.compile() {
        Ok(hir) => println!("{hir:#?}"),
        Err(err) => {
            let report: miette::Report = err.into();
            println!("{report:?}");
        }
    }
}
