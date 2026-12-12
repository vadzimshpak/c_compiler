use std::{iter::Peekable, slice::Iter};

use lexer::*;

use ast::c_ast::*;
use ast::c_ast::Statement::Expr;
use ast::c_ast::UnaryOp::{BitwiseNot, Negate, Plus, PreDecrement, PreIncrement};

type Tokens<'a> = Peekable<Iter<'a, Token>>;

pub fn parse_program(input: &[Token]) -> Result<Program, ParseError> {
    let mut tokens = input.iter().peekable();
    let mut functions = Vec::new();

    while tokens.peek().is_some() {
        let function = parse_function(&mut tokens)?;
        functions.push(function);
    }

    Ok(Program { functions })
}

fn parse_function(tokens: &mut Tokens<'_>) -> Result<Function, ParseError> {
    except(tokens, TokenKind::Int)?;

    let name = match tokens.next() {
        Some(token) => match &token.token_kind {
            TokenKind::Ident(name) => name.clone(),
            other => {
                return Err(ParseError {
                    message: format!("Ожидалось имя функции, получено: {other:?}"),
                    span: token.span,
                });
            }
        },
        None => {
            return Err(ParseError {
                message: format!("Ожидалось имя функции, но ввод закончился"),
                span: Span { start: 0, end: 0 },
            });
        }
    };

    except(tokens, TokenKind::LParen)?;
    except(tokens, TokenKind::Void)?;
    except(tokens, TokenKind::RParen)?;

    let block = parse_block(tokens)?;
    let return_type = Type::Int;

    Ok(Function {
        name,
        return_type,
        block,
    })
}

fn parse_block(tokens: &mut Tokens<'_>) -> Result<Block, ParseError> {
    let mut statements = Vec::new();

    except(tokens, TokenKind::LBrace)?;

    loop {
        match tokens.peek() {
            Some(token) if token.token_kind == TokenKind::RBrace => {
                tokens.next();
                break;
            }
            Some(_) => {
                let statement = parse_statement(tokens)?;
                statements.push(statement);
            }
            None => {
                return Err(ParseError {
                    message: "Неожиданный конец ввода, ожидалось '}'".to_string(),
                    span: Span { start: 0, end: 0 },
                });
            }
        }
    }

    Ok(Block { statements })
}

fn parse_statement(tokens: &mut Tokens<'_>) -> Result<Statement, ParseError> {
    match tokens.peek() {
        Some(token) if token.token_kind == TokenKind::LBrace => {
            Ok(Statement::Block(parse_block(tokens)?))
        }
        Some(token) if token.token_kind == TokenKind::Return => {
            tokens.next();

            match tokens.peek() {
                Some(token) if token.token_kind == TokenKind::Semicolon => {
                    tokens.next();
                    Ok(Statement::Return(None))
                }
                _ => {
                    let expr = Some(parse_expr(tokens)?);
                    except(tokens, TokenKind::Semicolon)?;
                    Ok(Statement::Return(expr))
                }
            }
        }
        _ => {
            let expr = Expr(parse_expr(tokens)?);
            except(tokens, TokenKind::Semicolon)?;
            Ok(expr)
        },
    }
}

fn parse_expr(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    parse_sum(tokens)
}

fn parse_sum(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    let mut left = parse_product(tokens)?;

    loop {
        let op = match tokens.peek() {
            Some(token) if token.token_kind == TokenKind::Plus => BinaryOp::Add,
            Some(token) if token.token_kind == TokenKind::Minus => BinaryOp::Sub,
            _ => break,
        };

        tokens.next();

        let right = parse_product(tokens)?;
        left = Expression::Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    }

    Ok(left)
}

fn parse_product(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    let mut left = parse_unary(tokens)?;

    loop {
        match tokens.peek() {
            Some(token) if token.token_kind == TokenKind::Star => {
                tokens.next();
                let right = parse_unary(tokens)?;
                left = Expression::Binary {
                    left: Box::new(left),
                    op: BinaryOp::Mul,
                    right: Box::new(right),
                }
            },
            _ => break,
        }
    }


    Ok(left)
}

fn parse_unary(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    match tokens.peek() {
        Some(token) if token.token_kind == TokenKind::Minus => {
            tokens.next();
            Ok(Expression::Unary {
                op: Negate,
                operand: Box::new(parse_unary(tokens)?),
            })
        },
        Some(token) if token.token_kind == TokenKind::Plus => {
            tokens.next();
            Ok(Expression::Unary {
                op: Plus,
                operand: Box::new(parse_unary(tokens)?),
            })
        },
        Some(token) if token.token_kind == TokenKind::Decrement => {
            tokens.next();
            Ok(Expression::Unary {
                op: PreDecrement,
                operand: Box::new(parse_unary(tokens)?),
            })
        }
        Some(token) if token.token_kind == TokenKind::Increment => {
            tokens.next();
            Ok(Expression::Unary {
                op: PreIncrement,
                operand: Box::new(parse_unary(tokens)?),
            })
        },
        Some(token) if token.token_kind == TokenKind::Tilde => {
            tokens.next();
            Ok(Expression::Unary {
                op: BitwiseNot,
                operand: Box::new(parse_unary(tokens)?),
            })
        },
        _ => parse_primary(tokens),
    }
}

fn parse_primary(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    match tokens.next() {
        Some(token) => match &token.token_kind {
            TokenKind::Number(n) => Ok(Expression::Number(*n)),
            TokenKind::LParen => {
                let expr = parse_expr(tokens)?;
                except(tokens, TokenKind::RParen)?;
                Ok(expr)
            }

            other => Err(ParseError {
                message: format!("Непредвиденный символ: {:?}", other),
                span: token.span,
            }),
        },
        None => Err(ParseError {
            message: "Неожиданный конец файла".to_string(),
            span: Span { start: 0, end: 0 },
        }),
    }
}

fn except(tokens: &mut Tokens<'_>, excepted: TokenKind) -> Result<(), ParseError> {
    match tokens.peek() {
        Some(token) if token.token_kind == excepted => {
            tokens.next();
            Ok(())
        }
        Some(token) => Err(ParseError {
            message: format!("Ожидался {:?}, получен {:?}", excepted, token.token_kind),
            span: token.span,
        }),
        None => Err(ParseError {
            message: format!("Ожидался {:?}, но ввод закончился", excepted),
            span: Span { start: 0, end: 0 },
        }),
    }
}

#[cfg(test)]
mod tests {
    use ast::c_ast::Expression::Number;
    use super::*;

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
                        statements: vec![
                            Statement::Return(Some(Expression::Number(0))),
                        ],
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

                panic!(
                    "Ошибка парсера: {}\nКод: {:?}",
                    error.message,
                    fragment
                )
            }
        };

        assert_eq!(
            program,
            Program {
                functions: vec![Function {
                    name: "main".to_string(),
                    return_type: Type::Int,
                    block: Block {
                        statements: vec![
                            Statement::Return(Some(Expression::Binary {
                                left: Box::new(Number(1)),
                                op: BinaryOp::Add,
                                right: Box::new(Number(1))
                            })),
                        ],
                    },
                }],
            }
        );

        println!("{program:#?}")
    }

    fn assert_return_expression(source: &str, expected: Expression) {
        let tokens = lex(source).expect("Ошибка лексера");
        let program = parse_program(&tokens).expect("Ошибка парсера");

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
}
