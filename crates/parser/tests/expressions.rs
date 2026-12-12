use ast::c_ast::Expression::Number;
use ast::c_ast::{BinaryOp, Expression, Statement, UnaryOp};
use lexer::lex;
use parser::parse_program;

fn assert_return_expression(source: &str, expected: Expression) {
    let tokens = lex(source).expect("Ошибка лексера");

    let program = parse_program(&tokens).unwrap_or_else(|err| {
        panic!(
            "Ошибка парсера на байтах {}..{} — {}",
            err.span.start, err.span.end, err.message
        )
    });

    assert_eq!(program.functions.len(), 1);
    assert_eq!(
        program.functions[0].block.statements,
        vec![Statement::Return(Some(expected))]
    );
}

fn unary(op: UnaryOp, operand: Expression) -> Expression {
    Expression::Unary {
        op,
        operand: Box::new(operand),
    }
}

#[test]
fn test_return_negate_left_operand() {
    assert_return_expression(
        "int main(void) { return -2 * 3; }",
        Expression::Binary {
            left: Box::new(unary(UnaryOp::Negate, Expression::Number(2))),
            op: BinaryOp::Mul,
            right: Box::new(Expression::Number(3)),
        },
    );
}

#[test]
fn test_return_negate_right_operand() {
    assert_return_expression(
        "int main(void) { return 2 * -3; }",
        Expression::Binary {
            left: Box::new(Expression::Number(2)),
            op: BinaryOp::Mul,
            right: Box::new(unary(UnaryOp::Negate, Expression::Number(3))),
        },
    );
}

#[test]
fn test_return_bitwise_not_negate() {
    assert_return_expression(
        "int main(void) { return ~-5; }",
        unary(
            UnaryOp::BitwiseNot,
            unary(UnaryOp::Negate, Expression::Number(5)),
        ),
    );
}

#[test]
fn test_return_unary_plus() {
    assert_return_expression(
        "int main(void) { return +5; }",
        unary(UnaryOp::Plus, Expression::Number(5)),
    );
}

#[test]
fn test_return_double_negate() {
    assert_return_expression(
        "int main(void) { return - -5; }",
        unary(
            UnaryOp::Negate,
            unary(UnaryOp::Negate, Expression::Number(5)),
        ),
    );
}

#[test]
fn test_subtraction_is_left_associative() {
    assert_return_expression(
        "int main(void) { return 2 - 3 - 4; }",
        Expression::Binary {
            left: Box::new(Expression::Binary {
                left: Box::new(Number(2)),
                op: BinaryOp::Sub,
                right: Box::new(Number(3)),
            }),
            op: BinaryOp::Sub,
            right: Box::new(Number(4)),
        },
    );
}

#[test]
fn test_multiplication_is_left_associative() {
    assert_return_expression(
        "int main(void) { return 2 * 3 - 5; }",
        Expression::Binary {
            left: Box::new(Expression::Binary {
                left: Box::new(Number(2)),
                op: BinaryOp::Mul,
                right: Box::new(Number(3)),
            }),
            op: BinaryOp::Sub,
            right: Box::new(Number(5)),
        },
    )
}

#[test]
fn test_multiplication_is_left_associative1() {
    assert_return_expression(
        "int main(void) { return 2 - 3 * 5; }",
        Expression::Binary {
            left: Box::new(Number(2)),
            op: BinaryOp::Sub,
            right: Box::new(Expression::Binary {
                left: Box::new(Number(3)),
                op: BinaryOp::Mul,
                right: Box::new(Number(5)),
            }),
        },
    )
}

#[test]
fn test_parens_is_left_associative() {
    assert_return_expression(
        "int main(void) { return 1 * (2 * 3); }",
        Expression::Binary {
            left: Box::new(Number(1)),
            op: BinaryOp::Mul,
            right: Box::new(Expression::Binary {
                left: Box::new(Number(2)),
                op: BinaryOp::Mul,
                right: Box::new(Number(3)),
            }),
        },
    )
}
