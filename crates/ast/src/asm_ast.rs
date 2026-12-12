use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Register {
    Eax,
    Ecx,
    Rax,
    Edx,
}

#[derive(Debug, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i32),
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Mov(Register, Operand),
    Ret,
    
    Push(Operand),
    Pop(Operand),
    
    Add(Register, Operand),
    Sub(Register, Operand),
    IMul(Register, Operand),
    
    Cdq,
    
    IDiv(Operand),
    Neg(Operand),
    Not(Operand),
    
    Or(Register, Operand),
    And(Register, Operand),
    Xor(Register, Operand),
    ShiftRight(Register, Operand),
    ShiftLeft(Register, Operand),
}

#[derive(Debug, PartialEq)]
pub struct AsmFunction {
    pub name: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, PartialEq)]
pub struct AsmProgram {
    pub functions: Vec<AsmFunction>,
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            Register::Eax => "eax",
            Register::Ecx => "ecx",
            Register::Rax => "rax",
            Register::Edx => "edx",
        };

        write!(f, "{name}")
    }
}
