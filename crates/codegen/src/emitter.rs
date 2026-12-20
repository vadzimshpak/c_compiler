use std::error::Error;
use std::fs;

use ast::asm_ast::{AsmFunction, AsmProgram, Instruction, Operand};


pub fn emit_program(asm_program: &AsmProgram, output_path: String) -> Result<(), Box<dyn Error>> {
    let mut output = String::from("bits 64\ndefault rel\n\nsection .text\nglobal main\n");

    for function in &asm_program.functions {
        output.push_str(&emit_function(function));
    }

    fs::write(output_path, output)?;

    Ok(())
}

fn emit_function(asm_function: &AsmFunction) -> String {
    let mut output = String::new();

    output.push_str(&format!("\n{}:\n", asm_function.name));

    for instruction in &asm_function.instructions {
        let format_instruction = emit_instruction(instruction);
        output.push_str(&format!("\t{}\n", format_instruction));
    }

    output
}

fn emit_instruction(instruction: &Instruction) -> String {
    match instruction {
        Instruction::Mov(l_operand, r_operand) => {
            format!("mov {}, {}", emit_operand(l_operand), emit_operand(r_operand))
        }
        Instruction::Add(register, operand) => {
            format!("add {}, {}", register, emit_operand(operand))
        }
        Instruction::Or(register, operand) => {
            format!("or {}, {}", register, emit_operand(operand))
        }
        Instruction::And(register, operand) => {
            format!("and {}, {}", register, emit_operand(operand))
        }
        Instruction::Xor(register, operand) => {
            format!("xor {}, {}", register, emit_operand(operand))
        }
        Instruction::ShiftLeft(register, operand) => {
            format!("shl {}, {}", register, emit_operand(operand))
        }
        Instruction::ShiftRight(register, operand) => {
            format!("sar {}, {}", register, emit_operand(operand))
        }
        Instruction::Sub(register, operand) => {
            format!("sub {}, {}", register, emit_operand(operand))
        }
        Instruction::IMul(register, operand) => {
            format!("imul {}, {}", register, emit_operand(operand))
        }
        Instruction::IDiv(operand) => {
            format!("idiv {}", emit_operand(operand))
        }
        Instruction::Cdq => "cdq".to_string(),
        Instruction::Push(operand) => {
            format!("push {}", emit_operand(operand))
        }
        Instruction::Pop(operand) => {
            format!("pop {}", emit_operand(operand))
        }
        Instruction::Neg(operand) => {
            format!("neg {}", emit_operand(operand))
        }
        Instruction::Not(operand) => {
            format!("not {}", emit_operand(operand))
        }
        Instruction::Test(register, operand) => {
            format!("test {}, {}", register, emit_operand(operand))
        }
        Instruction::Setz(register) => {
            format!("setz {}", register)
        }
        Instruction::Setnz(register) => {
            format!("setnz {}", register)
        }
        Instruction::Movzx(register, operand) => {
            format!("movzx {}, {}", register, emit_operand(operand))
        }
        Instruction::Cmp(register, operand) => {
            format!("cmp {}, {}", register, emit_operand(operand))
        }
        Instruction::Jnz(operand) => {
            format!("jnz {}", emit_operand(operand))
        }
        Instruction::Jz(operand) => {
            format!("jz {}", emit_operand(operand))
        }
        Instruction::Jmp(operand) => {
            format!("jmp {}", emit_operand(operand))
        }
        Instruction::Label(operand) => {
            format!("{}:", emit_operand(operand))
        }
        Instruction::Ret => "ret".to_string(),
    }
}

fn emit_operand(operand: &Operand) -> String {
    match operand {
        Operand::Register(register) => format!("{register}"),
        Operand::Immediate(immediate) => format!("{immediate}"),
        Operand::Label(name) => format!("{name}"),
        Operand::RegisterOffset(register, offset) => {
            if *offset > 0 {
                format!("[{register} + {offset}]")
            }
            else {
                format!("[{register} - {}]", offset.abs())
            }
        }
    }
}
