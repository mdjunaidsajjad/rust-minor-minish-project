mod exec;
mod lexer;
mod parser;

use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() >= 3 && args[1] == "-c" {
        let status = run_line(&args[2]);
        std::process::exit(status);
    }

    run_repl();
}

fn run_repl() {
    loop {
        print!("minish> ");
        if io::stdout().flush().is_err() {
            break;
        }

        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => {
                // EOF (Ctrl-D)
                println!();
                break;
            }
            Ok(_) => {
                let trimmed = line.trim_end_matches('\n');
                if trimmed.trim().is_empty() {
                    continue;
                }
                run_line(trimmed);
            }
            Err(_) => break,
        }
    }
}
fn run_line(line: &str) -> i32 {
    let tokens = match lexer::lex(line) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{}", e);
            return 1;
        }
    };

    if tokens.is_empty() {
        return 0;
    }

    let pipeline = match parser::parse(tokens) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e);
            return 1;
        }
    };

    exec::run_pipeline(&pipeline)
}
