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
    QSTRESC,
    QBOOL,
    QID,
    QOP(Op),
    QLOP(Op),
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

static ESCAPES: [u8;1] = [b'"'];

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
                b'0'..=b'9' => { state = State::QINT; begin=i }
                b'"' => { state = State::QSTR; begin=i+1 }
                b'.' => state = State::QOP(Op::DOT),
                b';' => tokens.push(Token::SEMI),
                b'+' => tokens.push(Token::OP(Op::PLUS)),
                b'-' => tokens.push(Token::OP(Op::MINUS)),
                b'/' => tokens.push(Token::OP(Op::DIV)),
                b'*' => tokens.push(Token::OP(Op::MULT)),
                b'!' => state = State::QOP(Op::NOT),
                b'&' => state = State::QOP(Op::BAND),
                b'|' => state = State::QOP(Op::BOR),
                b'^' => state = State::QOP(Op::BXOR),
                b'>' => state = State::QOP(Op::GT),
                b'<' => state = State::QOP(Op::LT),
                b'=' => state = State::QOP(Op::EQ),
                _=>()
            }
            State::QINT => match c {
                b'0'..=b'9' => {}
                b'.' => { state = State::QFLOAT }
                _=>{ state = State::Q0; tokens.push(Token::INT(&text[begin..i]))}//make sure to replace with a Q0 call instead of Q0
            }
            State::QFLOAT => match c {
                b'0'..=b'9' => {}
                _=>{ state = State::Q0; tokens.push(Token::FLOAT(&text[begin..i]))}
            }
            State::QSTR => match c{
                b'\\' => state = State::QSTRESC,
                b'"' => { state = State::Q0; tokens.push(Token::STR(&text[begin..i]))}
                _=>()
            }
            State::QSTRESC => {
                state = if ESCAPES.contains(&c){
                    State::QSTR
                } else {
                    panic!("Unrecognized Escape Character")
                };
            }
            State::QOP(ref op) => match op {
                Op::BAND => {
                    if c==b'&'{
                        state = State::QLOP(Op::AND)
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::BAND))
                    }
                }
                Op::BOR => {
                    if c==b'|'{
                        state = State::QLOP(Op::OR)
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::BOR))
                    }
                },
                Op::BXOR => {
                    if c==b'^'{
                        state = State::QLOP(Op::XOR)
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::BXOR))
                    }
                },
                Op::NOT => {
                    if c==b'='{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::NEQ))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::NOT))
                    }
                }
                Op::EQ => {
                    if c==b'='{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::EQ))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::ASGN)
                    }
                },
                Op::GT => {
                    if c==b'='{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::GE))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::GT))
                    }
                },
                Op::LT => {
                    if c==b'='{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::LE))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::LT))
                    }
                },
                Op::DOT => match c {
                    b'0'..=b'9' => { state = State::QFLOAT; begin=i; }
                    _=> { state = State::Q0; tokens.push(Token::OP(Op::DOT)) }
                }
                _=>()
            }
            State::QLOP(ref op) => match op {
                Op::AND =>{
                    if c==b'&'{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::EAND))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::AND))
                    }
                }
                Op::OR =>{
                    if c==b'|'{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::EOR))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::OR))
                    }
                }
                Op::XOR =>{
                    if c==b'^'{
                        state = State::Q0;
                        tokens.push(Token::OP(Op::EXOR))
                    } else {
                        state = State::Q0;
                        tokens.push(Token::OP(Op::XOR))
                    }
                }
                _=>()
            }
            _=>println!("Unrecognized Token!")
        }
    }
    tokens
}