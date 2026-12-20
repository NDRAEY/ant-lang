pub mod cli;
pub mod codegen;
pub mod ctxt;
pub mod flow;
pub mod lex;
pub mod link;
pub mod parse;
pub mod repr;
pub mod resolve;
pub mod tycheck;
pub mod util;

fn main() {
    cli::run();
}
