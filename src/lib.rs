#![deny(warnings)]

pub mod lexer;
pub mod parser;
pub mod c;
pub mod asm;
pub mod translator;

pub use lexer::lex;
pub use parser::parse_program;
pub use translator::lower;
pub use asm::emit_program;