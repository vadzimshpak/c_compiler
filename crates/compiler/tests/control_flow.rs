use ast::c_ast::{BinaryOp, Expression, Expression::Number, Program, Statement, UnaryOp};
use codegen::{emitter::emit_program, translator::lower};
use lexer::{TokenKind, lex};
use parser::parse_program;
use std::{env, fs, process};

fn parse(source: &str) -> Program {
    let tokens = lex(source).expect("lexing failed");
    parse_program(&tokens).expect("parsing failed")
}

fn emit(source: &str, case: &str) -> String {
    let assembly = lower(&parse(source)).expect("lowering failed");
    let output = env::temp_dir().join(format!("c-compiler-{case}-{}.asm", process::id()));
    emit_program(&assembly, output.to_str().unwrap().to_owned()).expect("emitting failed");
    let emitted = fs::read_to_string(&output);
    fs::remove_file(output).expect("removing temporary ASM failed");
    emitted.expect("reading generated ASM failed")
}

fn instructions(assembly: &str) -> Vec<&str> {
    assembly
        .lines()
        .filter_map(|line| line.strip_prefix('\t'))
        .collect()
}

fn body_before_return<'a>(lines: &'a [&str]) -> &'a [&'a str] {
    let [body @ .., jump, label, "ret"] = lines else {
        panic!("expected a jump to the return epilogue: {lines:?}");
    };
    let target = jump.strip_prefix("jmp ").expect("missing return jump");
    assert!(target.starts_with('.'));
    assert_eq!(label.strip_suffix(':'), Some(target));
    body
}

fn binary(left: Expression, op: BinaryOp, right: Expression) -> Expression {
    Expression::Binary {
        left: Box::new(left),
        op,
        right: Box::new(right),
    }
}

#[test]
fn lexer_distinguishes_logical_operators_and_control_flow_keywords() {
    use TokenKind::*;

    let tokens = lex("if else ! != = == & && | ||").expect("lexing failed");
    let kinds: Vec<_> = tokens.into_iter().map(|token| token.token_kind).collect();
    assert_eq!(
        kinds,
        [
            If,
            Else,
            Bang,
            NotEqual,
            Assign,
            EqualEqual,
            Ampersand,
            AmpersandAmpersand,
            Pipe,
            PipePipe,
        ]
    );
}

#[test]
fn logical_and_equality_operators_follow_c_precedence() {
    use BinaryOp::*;

    let program = parse("int main(void) { return !0 || 1 && 2 & 3 == 4 != 5; }");
    let not_zero = Expression::Unary {
        op: UnaryOp::LogicalNot,
        operand: Box::new(Number(0)),
    };
    let comparison = binary(binary(Number(3), Equal, Number(4)), NotEqual, Number(5));
    let masked = binary(Number(2), BitAnd, comparison);
    let conjunction = binary(Number(1), LogicalAnd, masked);
    assert_eq!(
        program.functions[0].block.statements,
        [Statement::Return(Some(binary(
            not_zero,
            LogicalOr,
            conjunction
        )))]
    );
}

#[test]
fn else_binds_to_the_nearest_if() {
    let program = parse("int main(void) { if (1) if (0) return 2; else return 3; return 4; }");
    let [
        Statement::If {
            condition: Number(1),
            then,
            else_branch: None,
        },
        Statement::Return(Some(Number(4))),
    ] = program.functions[0].block.statements.as_slice()
    else {
        panic!("expected an outer if without an else followed by a return");
    };
    let Statement::If {
        condition: Number(0),
        then,
        else_branch: Some(else_branch),
    } = then.as_ref()
    else {
        panic!("expected the inner if to own the else");
    };
    assert_eq!(then.as_ref(), &Statement::Return(Some(Number(2))));
    assert_eq!(else_branch.as_ref(), &Statement::Return(Some(Number(3))));
}

#[test]
fn logical_not_and_comparisons_emit_boolean_results() {
    for (case, source, expected) in [
        (
            "logical-not",
            "int main(void) { return !42; }",
            ["test eax, eax", "setz al", "movzx eax, al"],
        ),
        (
            "equal",
            "int main(void) { return 7 == 7; }",
            ["cmp eax, ecx", "setz al", "movzx eax, al"],
        ),
        (
            "not-equal",
            "int main(void) { return 7 != 2; }",
            ["cmp eax, ecx", "setnz al", "movzx eax, al"],
        ),
    ] {
        let assembly = emit(source, case);
        assert!(
            body_before_return(&instructions(&assembly)).ends_with(&expected),
            "{case}: {assembly}"
        );
    }
}

#[test]
fn logical_operators_can_jump_over_the_right_operand() {
    for (case, operator, jump) in [("logical-and", "&&", "jz "), ("logical-or", "||", "jnz ")] {
        let source = format!("int main(void) {{ return 2 {operator} 7; }}");
        let assembly = emit(&source, case);
        let lines = instructions(&assembly);
        let [
            left,
            test_left,
            branch,
            right,
            test_right,
            label,
            set,
            widen,
        ] = body_before_return(&lines)
        else {
            panic!("unexpected instruction sequence for {operator}: {assembly}");
        };
        assert_eq!((*left, *test_left), ("mov eax, 2", "test eax, eax"));
        let target = branch.strip_prefix(jump).expect("wrong short-circuit jump");
        assert!(target.starts_with('.'));
        assert_eq!((*right, *test_right), ("mov eax, 7", "test eax, eax"));
        assert_eq!(label.strip_suffix(':'), Some(target));
        assert_eq!((*set, *widen), ("setnz al", "movzx eax, al"));
    }
}

#[test]
fn if_else_jumps_to_local_labels_and_skips_the_other_branch() {
    let assembly = emit(
        "int main(void) { if (42) { 11; } else { 22; } return 33; }",
        "if-else",
    );
    let lines = instructions(&assembly);
    let [
        condition,
        test,
        jump_else,
        then,
        jump_end,
        else_label,
        otherwise,
        end_label,
        next,
    ] = body_before_return(&lines)
    else {
        panic!("unexpected if/else instruction sequence: {assembly}");
    };
    assert_eq!((*condition, *test), ("mov eax, 42", "test eax, eax"));
    let else_target = jump_else.strip_prefix("jz ").expect("missing false jump");
    let end_target = jump_end.strip_prefix("jmp ").expect("missing end jump");
    assert!(else_target.starts_with('.') && end_target.starts_with('.'));
    assert_ne!(else_target, end_target);
    assert_eq!(else_label.strip_suffix(':'), Some(else_target));
    assert_eq!(end_label.strip_suffix(':'), Some(end_target));
    assert_eq!(
        (*then, *otherwise, *next),
        ("mov eax, 11", "mov eax, 22", "mov eax, 33")
    );
}

#[test]
fn uninitialized_local_reserves_space_without_an_initial_store() {
    let assembly = emit(
        "int main(void) { int x; int y = 42; x = y; return x; }",
        "uninitialized-local",
    );
    let lines = instructions(&assembly);
    assert!(
        lines.starts_with(&[
            "push rbp",
            "mov rbp, rsp",
            "sub rsp, 8",
            "mov eax, 42",
            "mov [rbp - 8], eax",
            "mov eax, [rbp - 8]",
            "mov [rbp - 4], eax",
            "mov eax, [rbp - 4]",
        ]),
        "{assembly}"
    );
}

#[test]
fn declaration_requires_an_expression_after_equals() {
    let tokens = lex("int main(void) { int x = ; }").expect("lexing failed");
    assert!(parse_program(&tokens).is_err());
}

#[test]
fn uninitialized_local_cannot_be_redeclared_in_the_same_block() {
    let program = parse("int main(void) { int x; int x = 1; return x; }");
    assert!(lower(&program).is_err());
}

#[test]
fn chained_assignment_stores_the_same_value_from_right_to_left() {
    let assembly = emit(
        "int main(void) { int a = 0; int b = 0; return a = b = 42; }",
        "chained-assignment",
    );
    let lines = instructions(&assembly);
    let expected = ["mov eax, 42", "mov [rbp - 8], eax", "mov [rbp - 4], eax"];
    assert!(
        lines.windows(expected.len()).any(|w| w == expected),
        "{assembly}"
    );
}

#[test]
fn assignment_uses_the_nearest_visible_local() {
    let assembly = emit(
        "int main(void) {
            int x = 1;
            { int x = 2; x = 3; }
            { x = 4; }
            return x;
        }",
        "assignment-scope",
    );
    let lines = instructions(&assembly);
    let expected = [
        "mov eax, 3",
        "mov [rbp - 8], eax",
        "mov eax, 4",
        "mov [rbp - 4], eax",
        "mov eax, [rbp - 4]",
    ];
    assert!(
        lines.windows(expected.len()).any(|w| w == expected),
        "{assembly}"
    );
}

#[test]
fn assignment_rejects_invalid_targets() {
    for source in [
        "int main(void) { 1 = 2; }",
        "int main(void) { x = 1; }",
        "int main(void) { { int x = 0; } x = 1; }",
    ] {
        assert!(lower(&parse(source)).is_err(), "{source}");
    }
}

#[test]
fn if_without_else_continues_after_the_body() {
    let assembly = emit(
        "int main(void) { if (0) 11; return 33; }",
        "if-without-else",
    );
    let lines = instructions(&assembly);
    let lines = body_before_return(&lines);
    assert_eq!(&lines[..2], ["mov eax, 0", "test eax, eax"]);
    let target = lines[2].strip_prefix("jz ").expect("missing false jump");
    let label = format!("{target}:");
    let target_index = lines
        .iter()
        .position(|line| *line == label)
        .expect("missing target label");
    assert_eq!(lines[3], "mov eax, 11");
    assert!(target_index > 3);
    assert_eq!(lines.last(), Some(&"mov eax, 33"));
    assert!(
        lines[target_index + 1..lines.len() - 1]
            .iter()
            .all(|line| line.ends_with(':'))
    );
}
