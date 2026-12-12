use crate::c_ast::{Block, Expression, Function, BinaryOp, Program, Statement, UnaryOp};
use crate::asm_ast::{AsmFunction, AsmProgram, Instruction};
use crate::asm_ast::Operand::{Immediate, Register};
use crate::asm_ast::Register::{Eax, Ecx, Rax};

#[derive(Debug)]
pub struct CodegenError {
    pub message: String,
}

pub fn lower(program: &Program) -> Result<AsmProgram, CodegenError> {
    let mut functions = Vec::new();

    for function in &program.functions {
        functions.push(translate_function(function)?)
    }

    Ok(AsmProgram {
        functions
    })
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
        },
        Statement::Return(None) => {
            instructions.push(Instruction::Ret);
        },
        Statement::Block(block) => {
            instructions.extend(translate_block(block)?);
        },
        Statement::Expr(expression) => {
            instructions.extend(translate_expression(expression)?);
        }
    }

    Ok(instructions)
}

fn translate_expression(expression: &Expression) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match expression {
        Expression::Number(number) => {
            instructions.push(Instruction::Mov(Eax, Immediate(*number)))
        },
        Expression::Binary {left, op, right} => {
            instructions.extend(translate_expression(left)?);
            instructions.push(Instruction::Push(Register(Rax)));
            instructions.extend(translate_expression(right)?);
            instructions.push(Instruction::Mov(Ecx, Register(Eax)));
            instructions.push(Instruction::Pop(Register(Rax)));

            match op {
                BinaryOp::Add => instructions.push(Instruction::Add(Eax, Register(Ecx))),
                BinaryOp::Sub => instructions.push(Instruction::Sub(Eax, Register(Ecx))),
                BinaryOp::Mul => instructions.push(Instruction::IMul(Eax, Register(Ecx))),
            }
        }
        Expression::Unary {op, operand} => {
            instructions.extend(translate_unary(op, operand)?);
        }
    }

    Ok(instructions)
}

fn translate_unary(op: &UnaryOp, expression: &Expression) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match op {
        UnaryOp::Negate => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            instructions.push(Instruction::Neg(Register(Eax)));
        },
        UnaryOp::Plus => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
        },
        UnaryOp::BitwiseNot => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            instructions.push(Instruction::Not(Register(Eax)));
        },
        UnaryOp::PreDecrement => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            todo!("Обработать предекремент")
        },
        UnaryOp::PreIncrement => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            todo!("Обработать преинкремент")
        }
    }

    Ok(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asm_ast::Register::Rax;
    use crate::c_ast::Type;

    #[test]
    fn test_translate_nested_expression() {
        let program = Program {
            functions: vec![Function {
                name: "main".to_string(),
                return_type: Type::Int,
                block: Block {
                    statements: vec![Statement::Return(Some(
                        Expression::Binary {
                            left: Box::new(Expression::Number(10)),
                            op: BinaryOp::Sub,
                            right: Box::new(Expression::Binary {
                                left: Box::new(Expression::Number(2)),
                                op: BinaryOp::Mul,
                                right: Box::new(Expression::Number(3)),
                            }),
                        },
                    ))],
                },
            }],
        };

        let asm = lower(&program).expect("Ошибка трансляции");

        assert_eq!(asm.functions.len(), 1);
        assert_eq!(asm.functions[0].name, "main");

        assert_eq!(
            asm.functions[0].instructions,
            vec![
                // Левая часть внешнего вычитания: 10.
                Instruction::Mov(Eax, Immediate(10)),
                Instruction::Push(Register(Rax)),

                // Правая часть: 2 * 3.
                Instruction::Mov(Eax, Immediate(2)),
                Instruction::Push(Register(Rax)),
                Instruction::Mov(Eax, Immediate(3)),
                Instruction::Mov(Ecx, Register(Eax)),
                Instruction::Pop(Register(Rax)),
                Instruction::IMul(Eax, Register(Ecx)),

                // 10 - результат умножения.
                Instruction::Mov(Ecx, Register(Eax)),
                Instruction::Pop(Register(Rax)),
                Instruction::Sub(Eax, Register(Ecx)),
                Instruction::Ret,
            ],
        );
    }
}
