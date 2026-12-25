use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use ast::asm_ast::Operand::{Immediate, Label, Register, RegisterOffset};
use ast::asm_ast::Register::{Al, Eax, Ecx, Edx, Rax, Rbp, Rsp};
use ast::asm_ast::{AsmFunction, AsmProgram, Instruction};
use ast::c_ast::{BinaryOp, Block, Expression, Function, Program, Statement, UnaryOp};


static NEXT_LABEL: AtomicUsize = AtomicUsize::new(0);


#[derive(Debug)]
pub struct CodegenError {
    pub message: String,
}

#[derive(Default)]
struct FunctionContext {
    locals: Vec<HashMap<String, i32>>,
    stack_bytes: i32,
    return_label: String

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
    let mut context = FunctionContext::default();
    context.return_label = fresh_label(format!("return_{}", function.name.clone()));

    let block_instructions = translate_block(&function.block, &mut context)?;
    let mut prologue = vec![];
    let mut epilogue = vec![
        Instruction::Label(Label(context.return_label.clone())),
        Instruction::Ret
    ];
    
    if context.stack_bytes > 0 {
        prologue = vec![
            Instruction::Push(Register(Rbp)),
            Instruction::Mov(Register(Rbp), Register(Rsp)),
            Instruction::Sub(Rsp, Immediate(context.stack_bytes)),
        ];
        epilogue = vec![
            Instruction::Label(Label(context.return_label.clone())),
            Instruction::Mov(Register(Rsp), Register(Rbp)),
            Instruction::Pop(Register(Rbp)),
            Instruction::Ret
        ];
    }

    prologue.extend(block_instructions);
    prologue.extend(epilogue);


    Ok(AsmFunction {
        name: function.name.clone(),
        instructions: prologue,
    })
}

fn translate_block(block: &Block, context: &mut FunctionContext) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    context.locals.push(HashMap::new());

    for statement in &block.statements {
        instructions.extend(translate_statement(statement, context)?);
    }

    context.locals.pop();

    Ok(instructions)
}

fn translate_statement(statement: &Statement, context: &mut FunctionContext) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match statement {
        Statement::Return(Some(expression)) => {
            instructions.extend(translate_expression(expression, context)?);
            instructions.push(Instruction::Jmp(Label(context.return_label.clone())));
        }
        Statement::Return(None) => {
            instructions.push(Instruction::Jmp(Label(context.return_label.clone())));
        }
        Statement::Block(block) => {
            instructions.extend(translate_block(block, context)?);
        }
        Statement::Expr(expression) => {
            instructions.extend(translate_expression(expression, context)?);
        }
        Statement::If { condition, then, else_branch } => {
            let else_label = fresh_label("else".to_string());
            let end_label = fresh_label("end".to_string());

            instructions.extend(translate_expression(condition, context)?); // Возвращает разного рода EAX, наша задача проверить его на true
            instructions.push(Instruction::Test(Eax, Register(Eax)));
            instructions.push(Instruction::Jz(Label(else_label.clone()))); // Прыгаем в else при провальном тесте EAX

            instructions.extend(translate_statement(then, context)?);

            instructions.push(Instruction::Jmp(Label(end_label.clone()))); // Прыгаем в конец
            instructions.push(Instruction::Label(Label(else_label.clone()))); // Начало else блока

            if let Some(else_branch) = else_branch {
                instructions.extend(translate_statement(else_branch, context)?);
            }

            instructions.push(Instruction::Label(Label(end_label.clone())));
        }
        Statement::Declaration { name, initializer } => {

            let locals = context.locals.last_mut().ok_or_else(|| CodegenError {
                message: "Стек локальных переменных пуст...".to_string()
            })?;

            if locals.contains_key(name) {
                return Err(CodegenError {
                    message: format!("Переменная {name} уже объявлена...")
                })
            }

            context.stack_bytes += 4;

            locals.insert(name.clone(), context.stack_bytes);

            if let Some(expression) = initializer {
                instructions.extend(translate_expression(expression, context)?);
                instructions.push(Instruction::Mov(RegisterOffset(Rbp, -context.stack_bytes), Register(Eax))) // mov [rbp - stack_pos], eax
            }
        }
    }

    Ok(instructions)
}

fn translate_expression(expression: &Expression, context: &mut FunctionContext) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    fn calculate_both(
        left: &Box<Expression>,
        right: &Box<Expression>,
        instructions: &mut Vec<Instruction>,
        context: &mut FunctionContext,
    ) -> Result<(), CodegenError> {
        instructions.extend(translate_expression(left, context)?);
        instructions.push(Instruction::Push(Register(Rax)));
        instructions.extend(translate_expression(right, context)?);
        instructions.push(Instruction::Mov(Register(Ecx), Register(Eax)));
        instructions.push(Instruction::Pop(Register(Rax)));

        Ok(())
    }

    match expression {
        Expression::Number(number) => instructions.push(Instruction::Mov(Register(Eax), Immediate(*number))),
        Expression::Binary { left, op, right } => {

            match op {
                BinaryOp::BitOr => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Or(Eax, Register(Ecx)))
                },
                BinaryOp::BitAnd => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::And(Eax, Register(Ecx)))
                },
                BinaryOp::BitXor => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Xor(Eax, Register(Ecx)))
                },
                BinaryOp::ShiftRight => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::ShiftRight(Eax, Register(Ecx)))
                },
                BinaryOp::ShiftLeft => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::ShiftLeft(Eax, Register(Ecx)))
                },
                BinaryOp::Add => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Add(Eax, Register(Ecx)))
                },
                BinaryOp::Sub => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Sub(Eax, Register(Ecx)))
                },
                BinaryOp::Mul => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::IMul(Eax, Register(Ecx)))
                },
                BinaryOp::Div => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))) // Результат EAX
                },
                BinaryOp::Rem => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Cdq); // ECX:EDX знаковое расширение
                    instructions.push(Instruction::IDiv(Register(Ecx))); // Результат EAX
                    instructions.push(Instruction::Mov(Register(Eax), Register(Edx))); // Остаток в EDX
                },
                BinaryOp::LogicalAnd => {
                    // Должна вернуть в ZF 1 если один из expr FALSE, и 0 если оба TRUE
                    // Алгоритм здесь такой: нам не надо делать никаких лишних движений
                    // Все сделает флаг ZF
                    let label = fresh_label("logical_and".to_string());

                    instructions.extend(translate_expression(left, context)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false
                    instructions.push(Instruction::Jz(Label(label.clone()))); // Прыгаем если False

                    instructions.extend(translate_expression(right, context)?); // Кладет результат Expression в EAX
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

                    instructions.extend(translate_expression(left, context)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false
                    instructions.push(Instruction::Jnz(Label(label.clone()))); // Прыгаем если true

                    instructions.extend(translate_expression(right, context)?); // Кладет результат Expression в EAX
                    instructions.push(Instruction::Test(Eax, Register(Eax))); // ZF = 1 если EAX false

                    instructions.push(Instruction::Label(Label(label.clone())));
                    instructions.push(Instruction::Setnz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));
                }
                BinaryOp::Equal => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Cmp(Eax, Register(Ecx))); // ZF = 0 если равны
                    instructions.push(Instruction::Setz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));
                }
                BinaryOp::NotEqual => {
                    calculate_both(left, right, &mut instructions, context)?;
                    instructions.push(Instruction::Cmp(Eax, Register(Ecx))); // ZF = 0 если равны
                    instructions.push(Instruction::Setnz(Al));
                    instructions.push(Instruction::Movzx(Eax, Register(Al)));

                }
                BinaryOp::Assign => {
                    let Expression::Variable(name) = left.as_ref() else {
                        return Err(CodegenError {
                            message: "Левая часть присвоения должна быть переменной".to_string()
                        });
                    };

                    let offset = context
                        .locals
                        .iter()
                        .rev()
                        .find_map(|scope| scope.get(name))
                        .copied()
                        .ok_or_else(|| CodegenError {
                            message: format!("Переменная {name} не объявлена!")
                        })?;

                    instructions.extend(translate_expression(right, context)?);

                    instructions.push(Instruction::Mov(
                        RegisterOffset(Rbp, -offset),
                        Register(Eax)
                    ))
                }
            }
        }
        Expression::Variable(name) => {
            let offset = context
                .locals
                .iter()
                .rev()
                .find_map(|scope| scope.get(name));

            if let Some(offset) = offset {
                instructions.push(Instruction::Mov(Register(Eax), RegisterOffset(Rbp, -offset)))
            } else {
                return Err(CodegenError {
                    message: format!("Попытка получить несуществующую переменную: {name}")
                })
            }

        }
        Expression::Unary { op, operand } => {
            instructions.extend(translate_unary(op, operand, context)?);
        }
    }

    Ok(instructions)
}

fn translate_unary(
    op: &UnaryOp,
    expression: &Expression,
    context: &mut FunctionContext
) -> Result<Vec<Instruction>, CodegenError> {
    let mut instructions = Vec::new();

    match op {
        UnaryOp::Negate => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
            instructions.push(Instruction::Neg(Register(Eax)));
        }
        UnaryOp::Plus => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
        }
        UnaryOp::BitwiseNot => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
            instructions.push(Instruction::Not(Register(Eax)));
        }
        UnaryOp::PreDecrement => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
            todo!("Обработать предекремент")
        }
        UnaryOp::PreIncrement => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
            todo!("Обработать преинкремент")
        }
        UnaryOp::LogicalNot => {
            instructions.extend(translate_expression(expression, context)?); // result of expression in EAX
            instructions.push(Instruction::Test(Eax, Register(Eax)));
            instructions.push(Instruction::Setz(Al));
            instructions.push(Instruction::Movzx(Eax, Register(Al)));
        }
    }

    Ok(instructions)
}
