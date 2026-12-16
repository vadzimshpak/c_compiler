#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    Number(i32),
    Plus,
    Star,
    Minus,
    Decrement,
    Increment,
    Tilde,
    Slash,
    Percent,

    Ampersand,
    AmpersandAmpersand,
    Pipe,
    PipePipe,
    Caret,
    Greater,
    Less,

    ShiftRight,
    ShiftLeft,

    Int,
    Void,

    If,
    Else,
    While,
    Bang,       // !
    Assign,     // =
    EqualEqual, // ==
    NotEqual,   // !=

    Ident(String),
    LParen,   // (
    RParen,   // )
    LBrace,   // {
    RBrace,   // }
    LBracket, // [
    RBracket, // ]

    Semicolon, // ;
    Return,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub token_kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut chars = input.char_indices().peekable();
    let mut tokens = vec![];

    while let Some((start, ch)) = chars.next() {
        let mut span = Span {
            start,
            end: start + ch.len_utf8(),
        };

        let token_kind = match ch {
            '+' => match chars.peek() {
                Some((_, '+')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::Increment
                }
                _ => TokenKind::Plus,
            },
            '*' => TokenKind::Star,
            '-' => match chars.peek() {
                Some((_, '-')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::Decrement
                }
                _ => TokenKind::Minus,
            },
            '!' => match chars.peek() {
                Some((_, '=')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::NotEqual
                }
                _ => TokenKind::Bang,
            },
            '=' => match chars.peek() {
                Some((_, '=')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::EqualEqual
                }
                _ => TokenKind::Assign,
            },
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,

            '|' => match chars.peek() {
                Some((_, '|')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::PipePipe
                }
                _ => TokenKind::Pipe,
            },
            '&' => match chars.peek() {
                Some((_, '&')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::AmpersandAmpersand
                }
                _ => TokenKind::Ampersand,
            },
            '^' => TokenKind::Caret,
            '>' => match chars.peek() {
                Some((_, '>')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::ShiftRight
                },
                _ => TokenKind::Greater
            },
            '<' => match chars.peek() {
                Some((_, '<')) => {
                    chars.next();
                    span.end = start + 2;
                    TokenKind::ShiftLeft
                },
                _ => TokenKind::Less
            },

            '~' => TokenKind::Tilde,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            ';' => TokenKind::Semicolon,
            '0'..='9' => {
                let mut digits = String::from(ch);
                while let Some((_, digit)) = chars.next_if(|(_, ch)| ch.is_ascii_digit()) {
                    digits.push(digit);
                }

                span = Span {
                    start,
                    end: start + digits.len(),
                };

                TokenKind::Number(
                    digits
                        .parse::<i32>()
                        .map_err(|e| format!("Слишком большое число! {}", e))?,
                )
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut word = String::from(c);

                while let Some((_, next)) =
                    chars.next_if(|(_, ch)| ch.is_ascii_alphanumeric() || *ch == '_')
                {
                    word.push(next);
                }

                span = Span {
                    start,
                    end: start + word.len(),
                };

                match word.as_str() {
                    "return" => TokenKind::Return,
                    "int" => TokenKind::Int,
                    "void" => TokenKind::Void,
                    "if" => TokenKind::If,
                    "else" => TokenKind::Else,
                    "while" => TokenKind::While,
                    _ => TokenKind::Ident(word),
                }
            }
            c if c.is_whitespace() => continue,
            c => return Err(format!("Неизвестный символ! {}", c)),
        };

        tokens.push(Token { token_kind, span });
    }
    Ok(tokens)
}
