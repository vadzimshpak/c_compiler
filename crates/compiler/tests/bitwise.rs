use ast::c_ast::BinaryOp::{Add, BitAnd, BitOr, BitXor, Mul, ShiftLeft, ShiftRight};
use ast::c_ast::{BinaryOp, Expression, Expression::Number, Statement};
use codegen::{emitter::emit_program, translator::lower};
use lexer::{Span, Token, TokenKind, lex};
use parser::parse_program;
use std::{env, fs, process};

fn binary(left: Expression, op: BinaryOp, right: Expression) -> Expression {
    Expression::Binary {
        left: Box::new(left),
        op,
        right: Box::new(right),
    }
}

fn assert_return_expression(source: &str, expected: Expression) {
    let source = format!("int main(void) {{ return {source}; }}");
    let tokens = lex(&source).expect("lexing failed");
    let program = parse_program(&tokens).expect("parsing failed");
    assert_eq!(
        program.functions[0].block.statements,
        [Statement::Return(Some(expected))]
    );
}

#[test]
fn shift_tokens_consume_two_characters() {
    let tokens = lex("<< >> <>").expect("lexing failed");
    assert_eq!(
        tokens,
        [
            Token {
                token_kind: TokenKind::ShiftLeft,
                span: Span { start: 0, end: 2 },
            },
            Token {
                token_kind: TokenKind::ShiftRight,
                span: Span { start: 3, end: 5 },
            },
            Token {
                token_kind: TokenKind::Less,
                span: Span { start: 6, end: 7 },
            },
            Token {
                token_kind: TokenKind::Greater,
                span: Span { start: 7, end: 8 },
            },
        ]
    );
}

#[test]
fn bitwise_operators_follow_c_precedence() {
    let product = binary(Number(1), Mul, Number(2));
    let shift_count = binary(Number(1), Add, product);
    let shifted = binary(Number(1), ShiftLeft, shift_count);
    let masked = binary(Number(7), BitAnd, shifted);
    let xored = binary(Number(2), BitXor, masked);

    assert_return_expression(
        "8 | 2 ^ 7 & 1 << 1 + 1 * 2",
        binary(Number(8), BitOr, xored),
    );
}

#[test]
fn shifts_with_equal_precedence_associate_to_the_left() {
    assert_return_expression(
        "32 >> 2 << 1",
        binary(
            binary(Number(32), ShiftRight, Number(2)),
            ShiftLeft,
            Number(1),
        ),
    );
}

#[test]
fn parentheses_override_bitwise_precedence() {
    assert_return_expression(
        "(1 | 2) & 4",
        binary(binary(Number(1), BitOr, Number(2)), BitAnd, Number(4)),
    );
}

#[test]
fn bitwise_operators_emit_expected_instructions() {
    let tokens =
        lex("int main(void) { return (((-8 >> 1) & 7) ^ 2 | 1) << 2; }").expect("lexing failed");
    let program = parse_program(&tokens).expect("parsing failed");
    let assembly = lower(&program).expect("lowering failed");
    let output = env::temp_dir().join(format!("c-compiler-bitwise-{}.asm", process::id()));

    emit_program(&assembly, output.to_str().unwrap().to_owned()).expect("emitting failed");
    let emitted = fs::read_to_string(&output);
    fs::remove_file(output).expect("removing temporary ASM failed");
    let emitted = emitted.expect("reading generated ASM failed");

    let bitwise_mnemonics: Vec<_> = emitted
        .lines()
        .filter_map(|line| line.strip_prefix('\t'))
        .filter_map(|instruction| instruction.split_whitespace().next())
        .filter(|mnemonic| matches!(*mnemonic, "sar" | "shr" | "and" | "xor" | "or" | "shl"))
        .collect();

    assert_eq!(bitwise_mnemonics, ["sar", "and", "xor", "or", "shl"]);
}
