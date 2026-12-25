use ast::asm_ast::Instruction;
use ast::asm_ast::Operand::{Immediate, Label, Register, RegisterOffset};
use ast::asm_ast::Register::{Eax, Ecx, Edx, Rax, Rbp, Rsp};
use ast::c_ast::{BinaryOp, Block, Expression, Function, Program, Statement, Type, UnaryOp};
use codegen::translator::lower;

fn assert_return_instructions(instructions: &[Instruction], expected: &[Instruction]) {
    let [
        body @ ..,
        Instruction::Jmp(Label(target)),
        Instruction::Label(Label(epilogue)),
        Instruction::Ret,
    ] = instructions
    else {
        panic!("expected a jump to the return epilogue: {instructions:?}");
    };
    assert!(epilogue.starts_with('.'));
    assert_eq!(target, epilogue);
    assert_eq!(body, expected);
}

#[test]
fn test_translate_nested_expression() {
    let program = Program {
        functions: vec![Function {
            name: "main".to_string(),
            return_type: Type::Int,
            block: Block {
                statements: vec![Statement::Return(Some(Expression::Binary {
                    left: Box::new(Expression::Number(10)),
                    op: BinaryOp::Sub,
                    right: Box::new(Expression::Binary {
                        left: Box::new(Expression::Number(2)),
                        op: BinaryOp::Mul,
                        right: Box::new(Expression::Number(3)),
                    }),
                }))],
            },
        }],
    };

    let asm = lower(&program).expect("Ошибка трансляции");

    assert_eq!(asm.functions.len(), 1);
    assert_eq!(asm.functions[0].name, "main");

    assert_return_instructions(
        &asm.functions[0].instructions,
        &[
            // Левая часть внешнего вычитания: 10.
            Instruction::Mov(Register(Eax), Immediate(10)),
            Instruction::Push(Register(Rax)),
            // Правая часть: 2 * 3.
            Instruction::Mov(Register(Eax), Immediate(2)),
            Instruction::Push(Register(Rax)),
            Instruction::Mov(Register(Eax), Immediate(3)),
            Instruction::Mov(Register(Ecx), Register(Eax)),
            Instruction::Pop(Register(Rax)),
            Instruction::IMul(Eax, Register(Ecx)),
            // 10 - результат умножения.
            Instruction::Mov(Register(Ecx), Register(Eax)),
            Instruction::Pop(Register(Rax)),
            Instruction::Sub(Eax, Register(Ecx)),
        ],
    );
}

fn translate_return(expression: Option<Expression>) -> Vec<Instruction> {
    let program = Program {
        functions: vec![Function {
            name: "main".to_string(),
            return_type: if expression.is_some() {
                Type::Int
            } else {
                Type::Void
            },
            block: Block {
                statements: vec![Statement::Return(expression)],
            },
        }],
    };

    let mut asm = lower(&program).expect("translation failed");
    asm.functions.remove(0).instructions
}

#[test]
fn test_translate_signed_division() {
    let expression = Expression::Binary {
        left: Box::new(Expression::Unary {
            op: UnaryOp::Negate,
            operand: Box::new(Expression::Number(7)),
        }),
        op: BinaryOp::Div,
        right: Box::new(Expression::Number(3)),
    };

    assert_return_instructions(
        &translate_return(Some(expression)),
        &[
            Instruction::Mov(Register(Eax), Immediate(7)),
            Instruction::Neg(Register(Eax)),
            Instruction::Push(Register(Rax)),
            Instruction::Mov(Register(Eax), Immediate(3)),
            Instruction::Mov(Register(Ecx), Register(Eax)),
            Instruction::Pop(Register(Rax)),
            Instruction::Cdq,
            Instruction::IDiv(Register(Ecx)),
        ],
    );
}

#[test]
fn test_translate_remainder_as_right_operand() {
    let expression = Expression::Binary {
        left: Box::new(Expression::Number(10)),
        op: BinaryOp::Add,
        right: Box::new(Expression::Binary {
            left: Box::new(Expression::Number(7)),
            op: BinaryOp::Rem,
            right: Box::new(Expression::Number(3)),
        }),
    };

    assert_return_instructions(
        &translate_return(Some(expression)),
        &[
            Instruction::Mov(Register(Eax), Immediate(10)),
            Instruction::Push(Register(Rax)),
            Instruction::Mov(Register(Eax), Immediate(7)),
            Instruction::Push(Register(Rax)),
            Instruction::Mov(Register(Eax), Immediate(3)),
            Instruction::Mov(Register(Ecx), Register(Eax)),
            Instruction::Pop(Register(Rax)),
            Instruction::Cdq,
            Instruction::IDiv(Register(Ecx)),
            Instruction::Mov(Register(Eax), Register(Edx)),
            Instruction::Mov(Register(Ecx), Register(Eax)),
            Instruction::Pop(Register(Rax)),
            Instruction::Add(Eax, Register(Ecx)),
        ],
    );
}

#[test]
fn test_translate_bitwise_not_of_unary_plus() {
    let expression = Expression::Unary {
        op: UnaryOp::BitwiseNot,
        operand: Box::new(Expression::Unary {
            op: UnaryOp::Plus,
            operand: Box::new(Expression::Number(5)),
        }),
    };

    assert_return_instructions(
        &translate_return(Some(expression)),
        &[
            Instruction::Mov(Register(Eax), Immediate(5)),
            Instruction::Not(Register(Eax)),
        ],
    );
}

#[test]
fn test_translate_bare_return() {
    assert_return_instructions(&translate_return(None), &[]);
}

#[test]
fn early_return_uses_the_frame_epilogue_even_before_a_declaration() {
    let program = Program {
        functions: vec![Function {
            name: "main".to_string(),
            return_type: Type::Int,
            block: Block {
                statements: vec![
                    Statement::If {
                        condition: Expression::Number(1),
                        then: Box::new(Statement::Return(Some(Expression::Number(7)))),
                        else_branch: None,
                    },
                    Statement::Declaration {
                        name: "x".to_string(),
                        initializer: Some(Expression::Number(10)),
                    },
                    Statement::Return(Some(Expression::Variable("x".to_string()))),
                ],
            },
        }],
    };

    let asm = lower(&program).expect("translation failed");
    let [
        body @ ..,
        Instruction::Label(Label(epilogue)),
        restore_stack,
        restore_base,
        ret,
    ] = asm.functions[0].instructions.as_slice()
    else {
        panic!("expected a stack frame epilogue");
    };
    assert_eq!(
        &body[..3],
        [
            Instruction::Push(Register(Rbp)),
            Instruction::Mov(Register(Rbp), Register(Rsp)),
            Instruction::Sub(Rsp, Immediate(4)),
        ]
    );
    assert_eq!(
        *restore_stack,
        Instruction::Mov(Register(Rsp), Register(Rbp))
    );
    assert_eq!(*restore_base, Instruction::Pop(Register(Rbp)));
    assert_eq!(*ret, Instruction::Ret);
    assert!(!body.contains(&Instruction::Ret));

    let jump_to_epilogue = Instruction::Jmp(Label(epilogue.clone()));
    assert!(body.windows(2).any(|pair| {
        pair[0] == Instruction::Mov(Register(Eax), Immediate(7)) && pair[1] == jump_to_epilogue
    }));
    assert!(body.ends_with(&[
        Instruction::Mov(Register(Eax), RegisterOffset(Rbp, -4)),
        jump_to_epilogue,
    ]));
}
