use std::env;
use std::fs;

enum OPERATOR{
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

enum Tokens<'a> {
    INT(&'a str),
    FLOAT(&'a str),
    STR(&'a str),
    BOOL(&'a str),
    ID(&'a str),
    OP(OPERATOR),
    SEMI,
    SET,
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

enum States{
    Q0,
    QINT,
    QFLOAT,
    QSTR,
    QBOOL,
    QID,
    QOP(OPERATOR),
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

fn lexer(_text: & String){
    
}