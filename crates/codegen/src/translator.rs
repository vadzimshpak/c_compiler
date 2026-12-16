use std::sync::atomic::{AtomicUsize, Ordering};
use ast::asm_ast::Operand::{Immediate, Label, Register};
use ast::asm_ast::Register::{Al, Eax, Ecx, Edx, Rax};
use ast::asm_ast::{AsmFunction, AsmProgram, Instruction};
use ast::c_ast::{BinaryOp, Block, Expression, Function, Program, Statement, UnaryOp};


static NEXT_LABEL: AtomicUsize = AtomicUsize::new(0);


#[derive(Debug)]
pub struct CodegenError {
    pub message: String,
}

fn fresh_label(label_base: String) -> String {
    format!(".{}_{}", label_base, NEXT_LABEL.fetch_add(1, Ordering::Relaxed))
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
        Statement::If { condition, then, else_branch } => {
            let else_label = fresh_label("else".to_string());
            let end_label = fresh_label("end".to_string());

            instructions.extend(translate_expression(condition)?); // Возвращает разного рода EAX, наша задача проверить его на true
            instructions.push(Instruction::Test(Eax, Register(Eax)));
            instructions.push(Instruction::Jz(Label(else_label.clone()))); // Прыгаем в else при провальном тесте EAX

            instructions.extend(translate_statement(then)?);

            instructions.push(Instruction::Jmp(Label(end_label.clone()))); // Прыгаем в конец
            instructions.push(Instruction::Label(Label(else_label.clone()))); // Начало else блока

            if let Some(else_branch) = else_branch {
                instructions.extend(translate_statement(else_branch)?);
            }

            instructions.push(Instruction::Label(Label(end_label.clone())));
        }
    }

    Ok(instructions)
}

fn translate_expression(expression: &Expression) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    fn calculate_both(left: &Box<Expression>, right: &Box<Expression>, instructions: &mut Vec<Instruction>) -> Result<(), CodegenError> {
        instructions.extend(translate_expression(left)?);
        instructions.push(Instruction::Push(Register(Rax)));
        instructions.extend(translate_expression(right)?);
        instructions.push(Instruction::Mov(Ecx, Register(Eax)));
        instructions.push(Instruction::Pop(Register(Rax)));

        Ok(())
    }

    match expression {
        Expression::Number(number) => instructions.push(Instruction::Mov(Eax, Immediate(*number))),
        Expression::Binary { left, op, right } => {

            match op {
                BinaryOp::BitOr => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Or(Eax, Register(Ecx)))
                },
                BinaryOp::BitAnd => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::And(Eax, Register(Ecx)))
                },
                BinaryOp::BitXor => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Xor(Eax, Register(Ecx)))
                },
                BinaryOp::ShiftRight => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::ShiftRight(Eax, Register(Ecx)))
                },
                BinaryOp::ShiftLeft => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::ShiftLeft(Eax, Register(Ecx)))
                },
                BinaryOp::Add => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Add(Eax, Register(Ecx)))
                },
                BinaryOp::Sub => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Sub(Eax, Register(Ecx)))
                },
                BinaryOp::Mul => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::IMul(Eax, Register(Ecx)))
                },
                BinaryOp::Div => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))) // Результат EAX
                },
                BinaryOp::Rem => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))); // Результат EAX
                    instructions.push(Instruction::Mov(Eax, Register(Edx))); // Остаток в EDX
                },
                BinaryOp::LogicalAnd => {
                    // Должна вернуть в ZF 1 если один из expr FALSE, и 0 если оба TRUE
                    // Алгоритм здесь такой: нам не надо делать никаких лишних движений
                    // Все сделает флаг ZF
                    let label = fresh_label("logical_and".to_string());

                    instructions.extend(translate_expression(left)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false
                    instructions.push(Instruction::Jz(Label(label.clone()))); // Прыгаем если False

                    instructions.extend(translate_expression(right)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false

                    instructions.push(Instruction::Label(Label(label.clone())));
                    instructions.push(Instruction::Setnz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));
                },
                BinaryOp::LogicalOr => {
                    // Должна вернуть в ZF 1 если все expr FALSE и 0 если один из них TRUE
                    // Алгоритм здесь такой: нам не надо делать никаких лишних движений
                    // Все сделает флаг ZF
                    let label = fresh_label("logical_or".to_string());

                    instructions.extend(translate_expression(left)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false
                    instructions.push(Instruction::Jnz(Label(label.clone()))); // Прыгаем если true

                    instructions.extend(translate_expression(right)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false

                    instructions.push(Instruction::Label(Label(label.clone())));
                    instructions.push(Instruction::Setnz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));
                }
                BinaryOp::Equal => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Cmp(Eax, Register(Ecx))); // ZF = 0 если равны
                    instructions.push(Instruction::Setz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));
                }
                BinaryOp::NotEqual => {
                    calculate_both(left, right, &mut instructions)?;
                    instructions.push(Instruction::Cmp(Eax, Register(Ecx))); // ZF = 0 если равны
                    instructions.push(Instruction::Setnz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));

                }
                BinaryOp::Assign => {
                    todo!("Присваивание переменных, нужна работа переменных...")
                }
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
        UnaryOp::LogicalNot => {
            instructions.extend(translate_expression(expression)?); // result of expression in EAX
            instructions.push(Instruction::Test(Eax, Register(Eax)));
            instructions.push(Instruction::Setz(Al));
            instructions.push(Instruction::Movzx(Eax, Register(Al)));
        }
    }

    Ok(instructions)
}
