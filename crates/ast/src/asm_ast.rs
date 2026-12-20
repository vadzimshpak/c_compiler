use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Register {
    Al,
    Eax,
    Ecx,
    Rax,
    Edx,

    Rbp,
    Rsp
}

#[derive(Debug, PartialEq)]
pub enum Operand {
    Register(Register),
    RegisterOffset(Register, i32),
    Immediate(i32),
    Label(String),
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Mov(Operand, Operand),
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

    Test(Register, Operand),
    Setz(Register),
    Setnz(Register),
    Movzx(Register, Operand),

    Cmp(Register, Operand),

    Jnz(Operand),
    Jz(Operand),
    Jmp(Operand),
    
    Label(Operand)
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
            Register::Al => "al",
            Register::Eax => "eax",
            Register::Ecx => "ecx",
            Register::Rax => "rax",
            Register::Edx => "edx",

            Register::Rbp => "rbp",
            Register::Rsp => "rsp",
        };

        write!(f, "{name}")
    }
}
