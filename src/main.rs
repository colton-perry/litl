use std::collections::HashMap;
use std::env;
use std::fs;

enum Op{
    PLUS,
    MINUS,
    MULT,
    DIV,
    BAND,
    BOR,
    BXOR,
    BNOT,
    AND,
    OR,
    XOR,
    NOT,
    EQ,
    NEQ,
    GT,
    LT,
    GE,
    LE,
    EAND,
    EOR,
    EXOR,
    DOT
}

enum Token<'a> {
    INT(&'a str),
    FLOAT(&'a str),
    STR(&'a str),
    TRUE,
    FALSE,
    ID(&'a str),
    OP(Op),
    SEMI,
    SET,
    ASGN,
    IN,
    BSLASH,
    LPAREN,
    RPAREN,
    LBRACE,
    RBRACE,
    IF,
    UNL,
    COMMA
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Could not open the file!");

    let tokens = lexer(&contents);
}

enum State{
    Q0,
    QINT,
    QFLOAT,
    QSTR,
    QESC,
    QBOOL,
    QID,
    QOP(Op),
    QLOP,
    QEOP,
    QSEMI,
    QSET,
    QIN,
    QBSLASH,
    QLPAREN,
    QRPAREN,
    QLBRACE,
    QRBRACE,
    QIF,
    QUNL,
    QCOMMA
}

fn lexer<'a>(text: &'a String) -> Vec<Token<'a>> {

    let keywords = HashMap::from([
        ("true",Token::TRUE),
        ("false",Token::FALSE),
        ("set",Token::SET),
        ("if",Token::IF),
        ("unless",Token::UNL),
        ("in",Token::IN)
    ]);

    let mut state = State::Q0;
    let mut tokens: Vec<Token> = vec![];
    let mut begin: usize = 0;
    for (i,c) in text.bytes().enumerate() {
        match state {
            State::Q0 => match c {
                b'0'..=b'9' => { state = State::QINT; begin=i; }
                _=>()
            }
            State::QINT => match c {
                b'0'..=b'9' => {}
                b'.' => { state = State::QFLOAT }
                _=>{ state = break_num(c); tokens.push(Token::INT(&text[begin..i])); }
            }
            State::QFLOAT => match c {
                b'0'..=b'9' => {}
                _=>{ state = break_num(c); tokens.push(Token::FLOAT(&text[begin..i]))}
            }
            _=>()
        }
    }
    tokens
}

fn break_num(c: u8) -> State {
    match c {
        b'"' => return State::QSTR,
        b'+' => return State::QOP(Op::PLUS),
        b'*' => return State::QOP(Op::MULT),
        b'-' => return State::QOP(Op::MINUS),
        b'.' => return State::QOP(Op::DOT),
        b'/' => return State::QOP(Op::DIV),
        b'&' => return State::QOP(Op::BAND),
        b'|' => return State::QOP(Op::BOR),
        b'^' => return State::QOP(Op::BXOR),
        b'=' => return State::QOP(Op::EQ),
        b'!' => return State::QOP(Op::NOT),
        _=>()
    }
    State::Q0
}