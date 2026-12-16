use crate::{
    ctxt::{CompileCtxt, CompileInput},
    link::Linker,
};
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(required = true)]
    files: Vec<PathBuf>,

    #[arg(short, long)]
    linker: Option<Linker>,

    #[arg(long, num_args = 1.., allow_hyphen_values = true)]
    linker_flags: Vec<String>,
}

pub fn run() {
    let args = Args::parse();

    let mut ctxt = CompileCtxt::new(CompileInput {
        files: args.files,
        linker: args.linker.unwrap_or(Linker::Mold),
        linker_flags: args.linker_flags,
    });

    if let Err(err) = ctxt.compile() {
        let report: miette::Report = err.into();
        println!("{report:?}");
    }
}
