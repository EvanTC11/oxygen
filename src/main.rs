extern crate strum;
extern crate strum_macros;

use std::env::args;
use std::fs::{create_dir, File};
use std::io::{Read, Write};
use oxygen::parser::Parser;
use oxygen::code_generator::statements_to_c;
use oxygen::token::{get_tokens};
use std::process::Command;

fn main() -> anyhow::Result<()> {
    let mut f = File::open(args().nth(1).unwrap())?;
    let mut f_contents = String::new();
    f.read_to_string(&mut f_contents)?;

    let mut p = Parser {
        tokens: get_tokens(&f_contents)?
    };

    let mut stmts = p.parse()?;

    create_dir("out").unwrap_or_default();
    let mut f = File::create("out/out.c")?;
    f.write_all(statements_to_c(&mut stmts)?.as_bytes())?;

    let _ = /* if cfg!(target_os = "windows") { */ Command::new("gcc").arg("out.c").current_dir("out").output()?;
    Ok(())
}