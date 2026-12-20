use std::fs;
use ast::asm_ast::{AsmFunction, AsmProgram, Instruction, Operand};
use ast::asm_ast::Register::Eax;
use codegen::emitter::emit_program;

#[test]
fn test_emit_minimal_program() {
    let program = AsmProgram {
        functions: vec![AsmFunction {
            name: "main".to_string(),
            instructions: vec![
                Instruction::Mov(Operand::Register(Eax), Operand::Immediate(42)),
                Instruction::Ret,
            ],
        }],
    };

    emit_program(&program, "output.s".to_string()).expect("Ошибка записи ASM");

    let actual = fs::read_to_string("output.s").expect("Ошибка чтения ASM");

    let expected = concat!(
    "bits 64\n",
    "default rel\n",
    "\n",
    "section .text\n",
    "global main\n",
    "\n",
    "main:\n",
    "\tmov eax, 42\n",
    "\tret\n",
    );

    assert_eq!(actual, expected);
}
