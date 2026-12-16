use crate::{
    ctxt::{CompileCtxt, CompileInput},
    link::Linker,
};
use std::{path::PathBuf, str::FromStr};

pub mod codegen;
pub mod ctxt;
pub mod flow;
pub mod lex;
pub mod link;
pub mod parse;
pub mod resolve;
pub mod tycheck;
pub mod util;

fn main() {
    let mut ctxt = CompileCtxt::new(CompileInput {
        files: vec![PathBuf::from_str("/home/vyacheslav/ant/examples/raylib/test.ant").unwrap()],
        linker: Linker::Mold,
        linker_flags: vec![
            "/home/vyacheslav/ant/examples/raylib/raylib/lib/libraylib.a".to_string(),
            "-lm".to_string(),
            "-lX11".to_string(),
        ],
    });
    match ctxt.compile() {
        Ok(hir) => println!("{hir:#?}"),
        Err(err) => {
            let report: miette::Report = err.into();
            println!("{report:?}");
        }
    }
}
