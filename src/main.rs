use std::collections::HashMap;
use std::env;
use std::fs;
use std::iter::Peekable;

#[derive(Clone)]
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

#[derive(Clone)]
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
    LSQR,
    RSQR,
    IF,
    UNL,
    COMMA,
    COLON,
    EOF
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Could not open the file!");

    let tokens = lex(&contents);
    for token in tokens{
        let t = match token {
            Token::INT(int) => format!("Integer({int})"),
            Token::FLOAT(float) => format!("Float({float})"),
            Token::STR(s) => format!("String(\"{s}\")"),
            Token::TRUE => String::from("Bool(true)"),
            Token::FALSE => String::from("Bool(false)"),
            Token::ID(id) => format!("Identifier({id})"),
            Token::OP(op) => match op {
                Op::AND => String::from("Operator(&&)"),
                Op::BAND => String::from("Operator(&)"),
                Op::BOR => String::from("Operator(|)"),
                Op::BXOR => String::from("Operator(^)"),
                Op::DIV => String::from("Operator(/)"),
                Op::DOT => String::from("Operator(.)"),
                Op::EAND => String::from("Operator(&&&)"),
                Op::EOR => String::from("Operator(|||)"),
                Op::EQ => String::from("Operator(==)"),
                Op::EXOR => String::from("Operator(^^^)"),
                Op::GE => String::from("Operator(>=)"),
                Op::GT => String::from("Operator(>)"),
                Op::LE => String::from("Operator(<=)"),
                Op::LT => String::from("Operator(<)"),
                Op::MINUS => String::from("Operator(-)"),
                Op::MULT => String::from("Operator(*)"),
                Op::NEQ => String::from("Operator(!=)"),
                Op::NOT => String::from("Operator(!)"),
                Op::OR => String::from("Operator(||)"),
                Op::PLUS => String::from("Operator(+)"),
                Op::XOR => String::from("Operator(^^)")
            }
            Token::SEMI => String::from("Semicolon"),
            Token::SET => String::from("Set"),
            Token::ASGN => String::from("Assignment"),
            Token::IN => String::from("In"),
            Token::BSLASH => String::from("Backslash"),
            Token::LPAREN => String::from("Left Parenthesis"),
            Token::RPAREN => String::from("Right Parenthesis"),
            Token::LBRACE => String::from("Left Curly Brace"),
            Token::RBRACE => String::from("Right Curly Brace"),
            Token::LSQR => String::from("Left Square Bracket"),
            Token::RSQR => String::from("Right Square Bracket"),
            Token::IF => String::from("Branch(if)"),
            Token::UNL => String::from("Branch(unless)"),
            Token::COMMA => String::from(","),
            Token::COLON => String::from(":"),
            Token::EOF => String::from("END OF FILE")
        };
        println!("{t}");
    }
}

enum State{
    Q0,
    QINT,
    QFLOAT,
    QSTR,
    QSTRESC,
    QID,
    QOP(Op),
    QLOP(Op)
}

static ESCAPES: [u8;1] = [b'"'];

fn lex<'a>(text: &'a String) -> Peekable<impl Iterator<Item = Token<'a>>> {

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
            State::Q0 => state = break_state(c, &mut begin, i, &mut tokens),
            State::QINT => match c {
                b'0'..=b'9' => {}
                b'.' => { state = State::QFLOAT }
                _=>{ tokens.push(Token::INT(&text[begin..i])); state = break_state(c,&mut begin,i,&mut tokens) }
            }
            State::QFLOAT => match c {
                b'0'..=b'9' => {}
                _=>{ tokens.push(Token::FLOAT(&text[begin..i])); state = break_state(c,&mut begin,i,&mut tokens) }
            }
            State::QSTR => match c{
                b'\\' => state = State::QSTRESC,
                b'"' => { state = State::Q0; tokens.push(Token::STR(&text[begin..i])) }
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
                        tokens.push(Token::OP(Op::BAND));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                }
                Op::BOR => {
                    if c==b'|'{
                        state = State::QLOP(Op::OR)
                    } else {
                        tokens.push(Token::OP(Op::BOR));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                },
                Op::BXOR => {
                    if c==b'^'{
                        state = State::QLOP(Op::XOR)
                    } else {
                        tokens.push(Token::OP(Op::BXOR));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                },
                Op::NOT => {
                    if c==b'='{
                        tokens.push(Token::OP(Op::NEQ));
                        state = State::Q0
                    } else {
                        tokens.push(Token::OP(Op::NOT));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                }
                Op::EQ => {
                    if c==b'='{
                        tokens.push(Token::OP(Op::EQ));
                        state = State::Q0
                    } else {
                        tokens.push(Token::ASGN);
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                },
                Op::GT => {
                    if c==b'='{
                        tokens.push(Token::OP(Op::GE));
                        state = State::Q0
                    } else {
                        tokens.push(Token::OP(Op::GT));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                },
                Op::LT => {
                    if c==b'='{
                        tokens.push(Token::OP(Op::LE));
                        state = State::Q0
                    } else {
                        tokens.push(Token::OP(Op::LT));
                        state = break_state(c, &mut begin, i, &mut tokens)
                    }
                },
                Op::DOT => match c {
                    b'0'..=b'9' => { state = State::QFLOAT; begin=i-1; }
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
            State::QID => match c {
                b'0'..=b'9'|b'A'..=b'Z'|b'_'..=b'z' =>(),
                _=>{
                    if let Some(key) = keywords.get(&text[begin..i]){
                        tokens.push(key.clone())
                    } else {
                        tokens.push(Token::ID(&text[begin..i]))
                    }
                    state = break_state(c,&mut begin,i,&mut tokens)
                }
            }
        }
    }
    tokens.into_iter().peekable()
}

fn break_state(c: u8,begin: &mut usize,i: usize,tokens: &mut Vec<Token>) -> State{
    match c {
        b'"' => { *begin=i+1; State::QSTR }
        b'.' => State::QOP(Op::DOT),
        b'+' => { tokens.push(Token::OP(Op::PLUS)); State::Q0 },
        b'-' => { tokens.push(Token::OP(Op::MINUS)); State::Q0 },
        b'/' => { tokens.push(Token::OP(Op::DIV)); State::Q0 },
        b'*' => { tokens.push(Token::OP(Op::MULT)); State::Q0 },
        b'!' => State::QOP(Op::NOT),
        b'&' => State::QOP(Op::BAND),
        b'|' => State::QOP(Op::BOR),
        b'^' => State::QOP(Op::BXOR),
        b'>' => State::QOP(Op::GT),
        b'<' => State::QOP(Op::LT),
        b'=' => State::QOP(Op::EQ),
        b'\\' =>{ tokens.push(Token::BSLASH); State::Q0 }
        b'(' => { tokens.push(Token::LPAREN); State::Q0 }
        b')' => { tokens.push(Token::RPAREN); State::Q0 }
        b'{' => { tokens.push(Token::LBRACE); State::Q0 }
        b'}' => { tokens.push(Token::RBRACE); State::Q0 }
        b'[' => { tokens.push(Token::LSQR); State::Q0 }
        b']' => { tokens.push(Token::RSQR); State::Q0 }
        b',' => { tokens.push(Token::COMMA); State::Q0 }
        b':' => { tokens.push(Token::COLON); State::Q0 }
        b';' => { tokens.push(Token::SEMI); State::Q0 },
        b'0'..=b'9' => { *begin=i; State::QINT }
        b'A'..=b'Z'|b'_'..=b'z'=> { *begin=i; State::QID }
        _=>State::Q0
    }
}

enum Expr{
    SetExpr{
        id: String,
        value: Box<Expr>,
        in_expr: Option<Box<Expr>>
    },
    LambdaExpr{
        args: Box<Args>,
        expr: Vec<Expr>
    },
    IfExpr{
        cond: Box<Expr>,
        then: Box<Expr>,
        other: Box<Expr>
    },
    Binary{
        left: Box<Expr>,
        op: Op,
        right: Box<Expr>
    },
    Primary(Primary)
}

enum Args{
    Single(Box<Expr>),
    Multiple(Vec<Expr>)
}

enum Primary{
    Application{
        id: String,
        args: Option<Args>
    },
    Literal(Literal),
    Expr(Box<Expr>)
}

enum Literal{
    Number(Number),
    Str(String),
    List(Box<List>)
}

enum List{
    Range{
        begin: Expr,
        end: Expr,
        step: Expr
    },
    Fill{
        count: Expr,
        value: Expr
    },
    Values(Vec<Expr>)
}

enum Number{
    Int(i64),
    Float(f64)
}

struct Parser<'a,I> where I: Iterator<Item = Token<'a>>{
    tokens: Peekable<I> ,
    pos: usize
}

impl<'a,I> Parser<'a,I> where I: Iterator<Item = Token<'a>>{

    fn parse_list(&mut self) -> Expr {
        //parse an expression, expect colon, colon colon, or comma, parse, etc
        let first = self.parse_expression(0);
        match self.tokens.next().unwrap_or(Token::EOF) {
            Token::COLON => match self.tokens.peek().unwrap_or(&Token::EOF) {
                Token::COLON => { self.pos+=1; Expr::Primary(Primary::Literal(Literal::List(Box::new(List::Fill{count: first, value: self.parse_expression(0)})))) }
                _=> {
                    self.pos += 1;
                    let second = self.parse_expression(0);
                    match self.tokens.peek().unwrap_or(&Token::EOF) {
                        Token::RSQR => { self.pos+=1; Expr::Primary(Primary::Literal(Literal::List(Box::new(List::Range { begin: first, end: second, step: Expr::Primary(Primary::Literal(Literal::Number(Number::Int(1)))) }))))}
                        _=> {
                            self.pos+=1;
                            let third = self.parse_expression(0);
                            match self.tokens.next().unwrap_or(Token::EOF) {
                                Token::RSQR=>(),
                                _=>panic!("Unclosed Bracket in list declaration!")
                            }
                            Expr::Primary(Primary::Literal(Literal::List(Box::new(List::Range { begin: first, end: second, step: third }))))
                        }
                    }
                }
            }

            _=>panic!("Invalid Delimiter in list declaration!")
        }
    }

    fn parse_prefix(&mut self) -> Expr {
        match self.tokens.next().unwrap_or(Token::EOF) {
            Token::INT(int) => Expr::Primary(Primary::Literal(Literal::Number(Number::Int(int.parse().expect("Integer Token but not an Integer!"))))),
            Token::FLOAT(float) => Expr::Primary(Primary::Literal(Literal::Number(Number::Float(float.parse().expect("Float Token but not a Float!"))))),
            Token::STR(s) => Expr::Primary(Primary::Literal(Literal::Str(String::from(s)))),
            Token::LSQR => {
                let expr = self.parse_list();
                match self.tokens.next().unwrap_or(Token::EOF) {
                    Token::RSQR=>(),
                    _=>panic!("Unclosed Bracket in list declaration!")
                }
                expr
            }
        }
    }

    fn parse_expression(&mut self, min_bp: u8) -> Expr {

    }
}

fn parse(tokens: &Vec<Token>){
    
}