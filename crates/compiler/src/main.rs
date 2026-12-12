#![deny(warnings)]

use codegen::emitter::emit_program;
use codegen::translator::lower;
use lexer::lex;
use parser::parse_program;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let (Some(input_path), Some(output_path)) = (args.next(), args.next()) else {
        eprintln!("Использование: compiler.exe <input_path> <output_path>");
        return ExitCode::FAILURE;
    };

    let source = match std::fs::read_to_string(&input_path) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Не удалось прочитать файл {input_path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let tokens = match lex(&source) {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("Ошибка lexer! \n{e}");
            return ExitCode::FAILURE;
        }
    };

    let c_ast = match parse_program(&tokens) {
        Ok(c_ast) => c_ast,
        Err(e) => {
            eprintln!("Ошибка parser! \n{e:?}");
            return ExitCode::FAILURE;
        }
    };

    let nasm_ast = match lower(&c_ast) {
        Ok(nasm_ast) => nasm_ast,
        Err(e) => {
            eprintln!("Ошибка translator! \n{e:?}");
            return ExitCode::FAILURE;
        }
    };

    match emit_program(&nasm_ast, output_path) {
        Ok(asm) => asm,
        Err(e) => {
            eprintln!("Ошибка emitter! \n{e:?}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
