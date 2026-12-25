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
pub enum Statement {
    Return(Option<Expression>),
    Expr(Expression),
    Block(Block),
    If {
        condition: Expression,
        then: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    Declaration {
        name: String,
        initializer: Option<Expression>
    }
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
    },
    Variable(String),
}

#[derive(Debug, PartialEq)]
pub enum BinaryOp {
    Add,
    Mul,
    Sub,
    Div,
    Rem,
    
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,

    LogicalAnd,
    LogicalOr,

    Equal,
    NotEqual,
    
    Assign,
}

#[derive(Debug, PartialEq)]
pub enum UnaryOp {
    Plus,
    Negate,
    PreIncrement,
    PreDecrement,
    BitwiseNot,

    LogicalNot,
}

#[derive(Debug, PartialEq)]
pub enum Type {
    Int,
    Void,
}
