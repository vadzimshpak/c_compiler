use lexer::*;
use std::{iter::Peekable, slice::Iter};

use ast::c_ast::Statement::Expr;
use ast::c_ast::UnaryOp::{BitwiseNot, LogicalNot, Negate, Plus, PreDecrement, PreIncrement};
use ast::c_ast::*;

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
        Some(token) if token.token_kind == TokenKind::If => {
            tokens.next();
            except(tokens, TokenKind::LParen)?;

            let condition = parse_expr(tokens, 0)?;

            except(tokens, TokenKind::RParen)?;

            let then_branch = parse_statement(tokens)?;

            let else_branch = match tokens.peek() {
                Some(branch_token) if branch_token.token_kind == TokenKind::Else => {
                    tokens.next();
                    Some(Box::new(parse_statement(tokens)?))
                }
                _ => None
            };

            Ok(Statement::If {
                condition,
                then: Box::new(then_branch),
                else_branch
            })
        }
        Some(token) if token.token_kind == TokenKind::Int => {
            let int_span = token.span;
            except(tokens, TokenKind::Int)?;

            let token = tokens.next().ok_or_else(|| ParseError {
                message: "Ожидалось имя переменной".to_string(),
                span: int_span,
            })?;

            let TokenKind::Ident(name) = &token.token_kind else {
                return Err(ParseError {
                    message: format!("Ожидалось имя переменной, получен: {:?}", token.token_kind),
                    span: token.span
                })
            };

            let initializer = if tokens.peek().is_some_and(|t| {
                t.token_kind == TokenKind::Assign
            }) {
                tokens.next();
                Some(parse_expr(tokens, 0)?)
            } else {
                None
            };


            except(tokens, TokenKind::Semicolon)?;

            Ok(Statement::Declaration {
                name: name.clone(),
                initializer,
            })
        }
        Some(token) if token.token_kind == TokenKind::Return => {
            tokens.next();

            match tokens.peek() {
                Some(token) if token.token_kind == TokenKind::Semicolon => {
                    tokens.next();
                    Ok(Statement::Return(None))
                }
                _ => {
                    let expr = Some(parse_expr(tokens, 0)?);
                    except(tokens, TokenKind::Semicolon)?;
                    Ok(Statement::Return(expr))
                }
            }
        }
        _ => {
            let expr = Expr(parse_expr(tokens, 0)?);
            except(tokens, TokenKind::Semicolon)?;
            Ok(expr)
        }
    }
}

fn binary_precedence(kind: &BinaryOp) -> u8 {
    match kind {
        BinaryOp::Assign => 1,
        BinaryOp::LogicalOr => 5,
        BinaryOp::LogicalAnd => 6,
        BinaryOp::BitOr => 30,
        BinaryOp::BitXor => 31,
        BinaryOp::BitAnd => 32,
        BinaryOp::Equal | BinaryOp::NotEqual => 33,
        BinaryOp::ShiftLeft | BinaryOp::ShiftRight => 34,
        BinaryOp::Add | BinaryOp::Sub => 45,
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => 50,
    }
}

/// Разбирает выражение с учётом приоритета операторов.
///
/// Бинарное выражение имеет вид `<левый операнд> <оператор> <правый операнд>`.\
/// Каждый операнд сам является выражением, поэтому выражения могут быть
/// вложенными. Например, в `2 + 3 * 4` правый операнд `+` — это `3 * 4`.
fn parse_expr(tokens: &mut Tokens<'_>, min_prec: u8) -> Result<Expression, ParseError> {
    let mut left = parse_unary(tokens)?;

    loop {
        let op = match tokens.peek() {
            Some(token) if token.token_kind == TokenKind::Plus => BinaryOp::Add,
            Some(token) if token.token_kind == TokenKind::Minus => BinaryOp::Sub,
            Some(token) if token.token_kind == TokenKind::Star => BinaryOp::Mul,
            Some(token) if token.token_kind == TokenKind::Percent => BinaryOp::Rem,
            Some(token) if token.token_kind == TokenKind::Slash => BinaryOp::Div,
            Some(token) if token.token_kind == TokenKind::Pipe => BinaryOp::BitOr,
            Some(token) if token.token_kind == TokenKind::Caret => BinaryOp::BitXor,
            Some(token) if token.token_kind == TokenKind::Ampersand => BinaryOp::BitAnd,
            Some(token) if token.token_kind == TokenKind::ShiftLeft => BinaryOp::ShiftLeft,
            Some(token) if token.token_kind == TokenKind::ShiftRight => BinaryOp::ShiftRight,
            Some(token) if token.token_kind == TokenKind::AmpersandAmpersand => BinaryOp::LogicalAnd,
            Some(token) if token.token_kind == TokenKind::PipePipe => BinaryOp::LogicalOr,
            Some(token) if token.token_kind == TokenKind::EqualEqual => BinaryOp::Equal,
            Some(token) if token.token_kind == TokenKind::NotEqual => BinaryOp::NotEqual,
            Some(token) if token.token_kind == TokenKind::Assign => BinaryOp::Assign,

            _ => break,
        };

        let mut precedence = binary_precedence(&op);

        if min_prec <= precedence {
            tokens.next();

            if op == BinaryOp::Assign {
                precedence -= 1;
            }

            left = Expression::Binary {
                left: Box::new(left),
                op,
                right: Box::new(parse_expr(tokens, precedence + 1)?),
            };
        } else {
            break;
        }
    }

    Ok(left)
}

/// Пикает следующий токен
///
/// Если попался оператор - падает в рекурсию parse_unary \
/// Как только операторы прошли и наткнулся на неизвестность \
/// Переходит в parse_primary, там может быть 2 варианта
/// - Либо число
/// - Либо выражение в скобках
fn parse_unary(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    match tokens.peek() {
        Some(token) if token.token_kind == TokenKind::Minus => {
            tokens.next();
            Ok(Expression::Unary {
                op: Negate,
                operand: Box::new(parse_unary(tokens)?),
            })
        }
        Some(token) if token.token_kind == TokenKind::Plus => {
            tokens.next();
            Ok(Expression::Unary {
                op: Plus,
                operand: Box::new(parse_unary(tokens)?),
            })
        }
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
        }
        Some(token) if token.token_kind == TokenKind::Tilde => {
            tokens.next();
            Ok(Expression::Unary {
                op: BitwiseNot,
                operand: Box::new(parse_unary(tokens)?),
            })
        }
        Some(token) if token.token_kind == TokenKind::Bang => {
            tokens.next();
            Ok(Expression::Unary {
                op: LogicalNot,
                operand: Box::new(parse_unary(tokens)?),
            })
        }
        _ => parse_primary(tokens),
    }
}

fn parse_primary(tokens: &mut Tokens<'_>) -> Result<Expression, ParseError> {
    match tokens.next() {
        Some(token) => match &token.token_kind {
            TokenKind::Number(n) => Ok(Expression::Number(*n)),
            TokenKind::LParen => {
                let expr = parse_expr(tokens, 0)?;
                except(tokens, TokenKind::RParen)?;
                Ok(expr)
            }
            TokenKind::Ident(name) => Ok(Expression::Variable(name.clone())),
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
