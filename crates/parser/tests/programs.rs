use ast::c_ast::Expression::Number;
use ast::c_ast::{BinaryOp, Block, Expression, Function, Program, Statement, Type};
use lexer::lex;
use parser::parse_program;

#[test]
fn test_parse() {
    let source = "int main(void) { return 0; }";

    let tokens = lex(source).expect("Ошибка лексера");
    let program = parse_program(&tokens).expect("Ошибка парсера");

    assert_eq!(
        program,
        Program {
            functions: vec![Function {
                name: "main".to_string(),
                return_type: Type::Int,
                block: Block {
                    statements: vec![Statement::Return(Some(Expression::Number(0))),],
                },
            }],
        }
    );

    println!("{program:#?}")
}

#[test]
fn test_parse1() {
    let source = "int main(void) { return 1 + 1; }";

    let tokens = lex(source).expect("Ошибка лексера");

    let program = match parse_program(&tokens) {
        Ok(program) => program,
        Err(error) => {
            let fragment = source
                .get(error.span.start..error.span.end)
                .unwrap_or("<недоступен>");

            panic!("Ошибка парсера: {}\nКод: {:?}", error.message, fragment)
        }
    };

    assert_eq!(
        program,
        Program {
            functions: vec![Function {
                name: "main".to_string(),
                return_type: Type::Int,
                block: Block {
                    statements: vec![Statement::Return(Some(Expression::Binary {
                        left: Box::new(Number(1)),
                        op: BinaryOp::Add,
                        right: Box::new(Number(1))
                    })),],
                },
            }],
        }
    );

    println!("{program:#?}")
}
