use ast::asm_ast::Operand::{Immediate, Register};
use ast::asm_ast::Register::{Eax, Ecx, Edx, Rax};
use ast::asm_ast::{AsmFunction, AsmProgram, Instruction};
use ast::c_ast::{BinaryOp, Block, Expression, Function, Program, Statement, UnaryOp};

#[derive(Debug)]
pub struct CodegenError {
    pub message: String,
}

pub fn lower(program: &Program) -> Result<AsmProgram, CodegenError> {
    let mut functions = Vec::new();

    for function in &program.functions {
        functions.push(translate_function(function)?)
    }

    Ok(AsmProgram { functions })
}

fn translate_function(function: &Function) -> Result<AsmFunction, CodegenError> {
    Ok(AsmFunction {
        name: function.name.clone(),
        instructions: translate_block(&function.block)?,
    })
}

fn translate_block(block: &Block) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    for statement in &block.statements {
        instructions.extend(translate_statement(statement)?);
    }

    Ok(instructions)
}

fn translate_statement(statement: &Statement) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match statement {
        Statement::Return(Some(expression)) => {
            instructions.extend(translate_expression(expression)?);
            instructions.push(Instruction::Ret);
        }
        Statement::Return(None) => {
            instructions.push(Instruction::Ret);
        }
        Statement::Block(block) => {
            instructions.extend(translate_block(block)?);
        }
        Statement::Expr(expression) => {
            instructions.extend(translate_expression(expression)?);
        }
    }

    Ok(instructions)
}

fn translate_expression(expression: &Expression) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match expression {
        Expression::Number(number) => instructions.push(Instruction::Mov(Eax, Immediate(*number))),
        Expression::Binary { left, op, right } => {
            instructions.extend(translate_expression(left)?);
            instructions.push(Instruction::Push(Register(Rax)));
            instructions.extend(translate_expression(right)?);
            instructions.push(Instruction::Mov(Ecx, Register(Eax)));
            instructions.push(Instruction::Pop(Register(Rax)));

            match op {
                BinaryOp::BitOr => instructions.push(Instruction::Or(Eax, Register(Ecx))),
                BinaryOp::BitAnd => instructions.push(Instruction::And(Eax, Register(Ecx))),
                BinaryOp::BitXor => instructions.push(Instruction::Xor(Eax, Register(Ecx))),
                BinaryOp::ShiftRight => instructions.push(Instruction::ShiftRight(Eax, Register(Ecx))),
                BinaryOp::ShiftLeft => instructions.push(Instruction::ShiftLeft(Eax, Register(Ecx))),
                BinaryOp::Add => instructions.push(Instruction::Add(Eax, Register(Ecx))),
                BinaryOp::Sub => instructions.push(Instruction::Sub(Eax, Register(Ecx))),
                BinaryOp::Mul => instructions.push(Instruction::IMul(Eax, Register(Ecx))),
                BinaryOp::Div => {
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))) // Результат EAX
                },
                BinaryOp::Rem => {
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))); // Результат EAX
                    instructions.push(Instruction::Mov(Eax, Register(Edx))); // Остаток в EDX
                },
            }
        }
        Expression::Unary { op, operand } => {
            instructions.extend(translate_unary(op, operand)?);
        }
    }

    Ok(instructions)
}

fn translate_unary(
    op: &UnaryOp,
    expression: &Expression,
) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match op {
        UnaryOp::Negate => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            instructions.push(Instruction::Neg(Register(Eax)));
        }
        UnaryOp::Plus => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
        }
        UnaryOp::BitwiseNot => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            instructions.push(Instruction::Not(Register(Eax)));
        }
        UnaryOp::PreDecrement => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            todo!("Обработать предекремент")
        }
        UnaryOp::PreIncrement => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            todo!("Обработать преинкремент")
        }
    }

    Ok(instructions)
}
