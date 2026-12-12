#[derive(Debug, PartialEq)]
pub struct Program {
    pub functions: Vec<Function>,
}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub return_type: Type,
    pub block: Block,
}

#[derive(Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
}

#[derive(Debug, PartialEq)]
pub enum Type {
    Int,
    Void,
}

#[derive(Debug, PartialEq)]
pub enum Expression {
    Number(i32),
    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
    }
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Return(Option<Expression>),
    Expr(Expression),
    Block(Block),
}

#[derive(Debug, PartialEq)]
pub enum BinaryOp {
    Add,
    Mul,
    Sub,
}

#[derive(Debug, PartialEq)]
pub enum UnaryOp {
    Plus,
    Negate,
    PreIncrement,
    PreDecrement,
    BitwiseNot,
}

impl Expression {
    pub fn pretty_print(&self) {
        println!("{:#?}", self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pretty_print() {
        let expr = Expression::Binary {
            left: Box::new(Expression::Binary {
                left: Box::new(Expression::Number(5)),
                op: BinaryOp::Add,
                right: Box::new(Expression::Number(4)),
            }),
            op: BinaryOp::Sub,
            right: Box::new(Expression::Number(2)),
        };

        expr.pretty_print();
    }
}
