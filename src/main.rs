use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs;
use std::iter::Peekable;
use std::rc::Rc;

#[derive(Clone)]
enum Token<'a> {
    INT(&'a str),
    FLOAT(&'a str),
    STR(&'a str),
    TRUE,
    FALSE,
    ID(&'a str),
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

impl<'a> Token<'a> {
    fn string(&self) -> String {
        match self {
            Token::INT(int) => format!("Integer({int})"),
            Token::FLOAT(float) => format!("Float({float})"),
            Token::STR(s) => format!("String(\"{s}\")"),
            Token::TRUE => String::from("Bool(true)"),
            Token::FALSE => String::from("Bool(false)"),
            Token::ID(id) => format!("Identifier({id})"),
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
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Could not open the file!");

    let tokens = lex(&contents);
    let t = parse(tokens);
    interpret(t);
}

enum State {
    Q0,
    QINT,
    QFLOAT,
    QSTR,
    QSTRESC,
    QID,
    QSYMBOL,
}

static ESCAPES: [u8;1] = [b'"'];

fn lex<'a>(text: &'a String) -> Peekable<impl Iterator<Item = Token<'a>>> {

    let keywords = HashMap::from([
        ("true",Token::TRUE),
        ("false",Token::FALSE),
        ("set",Token::SET),
        ("if",Token::IF),
        ("unless",Token::UNL),
        ("in",Token::IN),
        ("=",Token::ASGN)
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
                b'!'|b'#'..=b'\''|b'*'|b'+'|b'-'|b'/'|b'<'..=b'@'|b'^'|b'|'|b'~' => {
                    if text.as_bytes()[i-1]==b'.'{
                        tokens.push(Token::INT(&text[begin..i-1]));
                        begin = i-1;
                        state = State::QSYMBOL;
                    } else {
                        tokens.push(Token::FLOAT(&text[begin..i]));
                        begin = i;
                        state = State::QSYMBOL;
                    }
                }
                b'.' => {
                    if text.as_bytes()[i-1]==b'.'{
                        tokens.push(Token::INT(&text[begin..i-1]));
                        begin = i-1;
                        state = State::QSYMBOL;
                    } else {
                        tokens.push(Token::FLOAT(&text[begin..i]));
                        begin = i;
                        state = State::QSYMBOL;
                    }
                }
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
            State::QSYMBOL => match c {
                b'!'|b'#'..=b'\''|b'*'|b'+'|b'-'..=b'/'|b'<'..=b'@'|b'^'|b'|'|b'~' => {}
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
    match state {
        State::Q0=>(),
        State::QINT => tokens.push(Token::INT(&text[begin..])),
        State::QFLOAT => tokens.push(Token::FLOAT(&text[begin..])),
        State::QSTR => panic!("Nonterminated String Literal"),
        State::QSTRESC => panic!("Escape At End Of File"),
        State::QID => 
        if let Some(key) = keywords.get(&text[begin..]){
            tokens.push(key.clone())
        } else {
            tokens.push(Token::ID(&text[begin..]))
        }
        State::QSYMBOL => 
        if let Some(key) = keywords.get(&text[begin..]){
            tokens.push(key.clone())
        } else {
            tokens.push(Token::ID(&text[begin..]))
        }
    }

    for token in tokens.clone(){
        let t = token.string();
        println!("{t}");
    }
    tokens.into_iter().peekable()
}

fn break_state(c: u8,begin: &mut usize,i: usize,tokens: &mut Vec<Token>) -> State{
    match c {
        b'"' => { *begin=i+1; State::QSTR }
        b'!'|b'#'..=b'\''|b'*'|b'+'|b'-'..=b'/'|b'<'..=b'@'|b'^'|b'|'|b'~' => { *begin=i; State::QSYMBOL },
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

#[allow(dead_code)]
enum Statement {
    Set(Set),
    Expr(Expr)
}

#[allow(dead_code)]
#[derive(Clone)]
struct Set {
    id: String,
    expr: Expr,
    expr_in: Option<Expr>
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum Expr {
    Application{
        func: Box<Expr>,
        arg: Box<Expr>
    },
    Literal(Literal),
    Identifier(String),
    If{
        cond: Box<Expr>,
        then: Box<Expr>,
        other: Box<Expr>
    },
    Lambda{
        param: String,
        body: Box<Expr>
    },
    Expr(Box<Expr>)
}


#[allow(dead_code)]
#[derive(Debug, Clone)]
enum Literal {
    Number(Number),
    Char(char),
    List(Box<List>),
    None
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum List {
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

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum Number {
    Int(i64),
    Float(f64)
}

struct Prefix {
    rbp: u8
}

struct Infix {
    lbp: u8,
    rbp: u8
}

struct Postfix {
    lbp: u8
}

struct Parser<'a,I> where I: Iterator<Item = Token<'a>>{
    tokens: Peekable<I>,
    prefix_table: HashMap<&'a str,Prefix>,
    infix_table: HashMap<&'a str,Infix>,
    postfix_table: HashMap<&'a str,Postfix>
}

impl<'a,I> Parser<'a,I> where I: Iterator<Item = Token<'a>>{

    fn parse_list(&mut self) -> Expr {
        let first = self.parse_expression(0);
        match self.tokens.peek().unwrap_or(&Token::EOF) {
            Token::COLON => { 
                self.tokens.next(); 
                match self.tokens.peek().unwrap_or(&Token::EOF) {
                    Token::COLON => {
                        self.tokens.next();
                        let second = self.parse_expression(0);
                        match self.tokens.peek().unwrap_or(&Token::EOF) {
                            Token::RSQR => {self.tokens.next(); Expr::Literal(Literal::List(Box::new(List::Fill{count: first, value: second})))}
                            tok=>{ println!("{:?}",tok.string()); panic!("Unclosed Bracket in list declaration!")}
                        }
                    }
                    _=> {
                        let second = self.parse_expression(0);
                        match self.tokens.peek().unwrap_or(&Token::EOF) {
                            Token::RSQR => {self.tokens.next(); Expr::Literal(Literal::List(Box::new(List::Range { begin: first, end: second, step: Expr::Literal(Literal::Number(Number::Int(1))) })))}
                            Token::COLON=> {
                                self.tokens.next();
                                let third = self.parse_expression(0);
                                match self.tokens.peek().unwrap_or(&Token::EOF) {
                                    Token::RSQR=>(),
                                    tok=>{ print!("\n{:?}",tok.string()); panic!("Unclosed Bracket in list declaration!")}
                                };
                                self.tokens.next();
                                Expr::Literal(Literal::List(Box::new(List::Range { begin: first, end: second, step: third })))
                            }
                            tok=>{ println!("{:?}",tok.string()); panic!("Unexpected Delimiter!")}
                        }
                    }
                }
            }
            Token::COMMA => {
                self.tokens.next();
                let mut vals = vec![first];
                loop {
                    let val = self.parse_expression(0);
                    vals.push(val);
                    match self.tokens.peek().unwrap_or(&Token::EOF) {
                        Token::COMMA => (),
                        Token::RSQR => break,
                        tok=>{ println!("{:?}",tok.string()); panic!("Expected `,` or `]`, but recieved neither!")}
                    };
                    self.tokens.next();
                }
                Expr::Literal(Literal::List(Box::new(List::Values(vals))))
            }
            tok=>{ println!("{:?}",tok.string()); panic!("Invalid Delimiter in list declaration!")}
        }
    }

    fn parse_string(&self, s: &str) -> Vec<Expr> {
        let mut v: Vec<Expr> = vec![];
        for c in s.chars() {
            v.push(Expr::Literal(Literal::Char(c)))
        }
        v
    }

    #[allow(dead_code)]
    fn parse_unary(&mut self) -> Expr {
        match *self.tokens.peek().unwrap_or(&Token::EOF) {
            Token::INT(int) => { self.tokens.next(); Expr::Literal(Literal::Number(Number::Int(int.parse().expect("Integer Token but not an Integer!")))) }
            Token::FLOAT(float) => { self.tokens.next(); Expr::Literal(Literal::Number(Number::Float(float.parse().expect("Float Token but not a Float!")))) }
            Token::STR(s) => {
                self.tokens.next();
                let string = self.parse_string(s);
                if string.len()>1{
                    Expr::Literal(Literal::List(Box::new(List::Values(string))))
                } else {
                    string[0].clone()
                }
            }
            Token::LSQR => {
                self.tokens.next();
                self.parse_list()
            }
            Token::LPAREN => {
                self.tokens.next();
                let expr = self.parse_expression(0);
                match self.tokens.peek().unwrap_or(&Token::EOF) {
                    Token::RPAREN => self.tokens.next(),
                    tok=>{ println!("{:?}",tok.string()); panic!("Unclosed Parentheses!")}
                };
                expr
            }
            Token::ID(id) => {
                self.tokens.next();
                if let Some(prefix) = self.prefix_table.get(id){
                    match self.tokens.peek().unwrap_or(&Token::EOF){
                        Token::RPAREN|Token::COMMA|Token::EOF => Expr::Identifier(id.to_string()+"u"),
                        _=>Expr::Application { func: Box::new(Expr::Identifier(id.to_string()+"u")), arg: Box::new(self.parse_expression(prefix.rbp)) }
                    }
                    
                } else if let Some(infix) = self.infix_table.get(id) {
                    match self.tokens.peek().unwrap_or(&Token::EOF){
                        Token::RPAREN|Token::COMMA|Token::EOF => Expr::Identifier(id.to_string()),
                        _=>Expr::Lambda{ param: "\\".to_string(), body: Box::new(Expr::Application{ func: Box::new(Expr::Application{ func: Box::new(Expr::Identifier(id.to_string())), arg: Box::new(Expr::Identifier("\\".to_string())) }), arg: Box::new(self.parse_expression(infix.rbp)) }) }
                    }
                } else if let Some(_postfix) = self.postfix_table.get(id) {
                    match self.tokens.peek().unwrap_or(&Token::EOF){
                        Token::RPAREN|Token::COMMA|Token::EOF => Expr::Identifier(id.to_string()+"p"),
                        tok=>panic!("Improper use of postfix operator {id} preceeding {:?}!",tok.string())
                    }
                } else if id=="_" {
                    Expr::Literal(Literal::None)
                } else {
                    Expr::Identifier(id.to_string())
                }
            }
            _=>Expr::Literal(Literal::None)
        }
    }

    fn parse_set(&mut self) -> Set {
        if let Some(Token::ID(id)) = self.tokens.peek() {
            let id = *id;
            self.tokens.next();
            match self.tokens.peek().unwrap_or(&Token::EOF){
                Token::ASGN => {
                    self.tokens.next();
                    let expr = self.parse_expression(0);
                    let expr_in = match self.tokens.peek(){
                        Some(Token::IN) => {
                            self.tokens.next();
                            Some(self.parse_expression(0))
                        }
                        _=>None
                    };
                    Set { id:id.to_string(), expr, expr_in}
                }
                tok=> panic!("Expected assignment operator (`=`), but found {:?} instead!",tok.string())
            }
        } else {
                panic!("Expected identifier following `set`!")
        }
    }

    fn parse_unl(&mut self) -> Expr {
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LPAREN => self.tokens.next(),
            tok=> panic!("Expected Left Parenthesis(`(`) after `if`, but found {:?} instead!",tok.string())
        };
        let cond = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RPAREN => self.tokens.next(),
            tok=> panic!("Expected Right Parenthesis(`)`) after `if` condition, but found {:?} instead!",tok.string())
        };
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LBRACE => self.tokens.next(),
            tok=> panic!("Expected Left Curly Brace(`{{`) after `if` condition, but found {:?} instead!",tok.string())
        };
        let then = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RBRACE => self.tokens.next(),
            tok=> panic!("Expected Right Curly Brace(`}}`) after `if` condition, but found {:?} instead!",tok.string())
        };
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LBRACE => self.tokens.next(),
            tok=> panic!("Expected Left Curly Brace(`{{`) after `if` condition, but found {:?} instead!",tok.string())
        };
        let other = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RBRACE => self.tokens.next(),
            tok=> panic!("Expected Right Curly Brace(`}}`) after `if` condition, but found {:?} instead!",tok.string())
        };
        Expr::If { cond: Box::new(Expr::Application { func: Box::new(Expr::Identifier("!u".to_string())), arg: cond}), then, other }
    }

    fn parse_if(&mut self) -> Expr {
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LPAREN => self.tokens.next(),
            tok=> panic!("Expected Left Parenthesis(`(`) after `if`, but found {:?} instead!",tok.string())
        };
        let cond = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RPAREN => self.tokens.next(),
            tok=> panic!("Expected Right Parenthesis(`)`) after `if` condition, but found {:?} instead!",tok.string())
        };
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LBRACE => self.tokens.next(),
            tok=> panic!("Expected Left Curly Brace(`{{`) after `if` condition, but found {:?} instead!",tok.string())
        };
        let then = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RBRACE => self.tokens.next(),
            tok=> panic!("Expected Right Curly Brace(`}}`) after `if` condition, but found {:?} instead!",tok.string())
        };
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::LBRACE => self.tokens.next(),
            tok=> panic!("Expected Left Curly Brace(`{{`) after `if` condition, but found {:?} instead!",tok.string())
        };
        let other = Box::new(self.parse_expression(0));
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::RBRACE => self.tokens.next(),
            tok=> panic!("Expected Right Curly Brace(`}}`) after `if` condition, but found {:?} instead!",tok.string())
        };
        Expr::If { cond, then, other }
    }

    fn parse_lambda(&mut self) -> Expr {
        match self.tokens.peek().unwrap_or(&Token::EOF) {
            Token::ID(id) =>{
                let id = *id;
                self.tokens.next();
                match self.tokens.peek().unwrap_or(&Token::EOF) {
                    Token::COMMA => {
                        self.tokens.next();
                        Expr::Lambda { param: id.to_string(), body: Box::new(self.parse_lambda()) }
                    }
                    Token::RPAREN => {
                        self.tokens.next();
                        match self.tokens.peek().unwrap_or(&Token::EOF) {
                            Token::LBRACE => {
                                self.tokens.next();
                                let expr = Expr::Lambda { param: id.to_string(), body: Box::new(self.parse_expression(0)) };
                                match self.tokens.peek().unwrap_or(&Token::EOF) {
                                    Token::RBRACE => self.tokens.next(),
                                    tok=>panic!("Expected closing brace, but found {:?} instead!",tok.string())
                                };
                                expr
                            }
                            tok=>panic!("Expected Left Curly Bracy(`{{`), but found {:?}!",tok.string())
                        }
                    }
                    tok=>panic!("Expected Right Parenthesis(`)`), or Comma(`,`), but found {:?}!",tok.string())
                }
            }
            tok=>panic!("Expected Identifier at lambda declaration, but found {:?} instead!",tok.string())
        }
    }

    fn parse_expression(&mut self, min_bp: u8) -> Expr {
        let mut lhs = match self.tokens.peek().unwrap_or(&Token::EOF) {
            Token::UNL => {
                self.tokens.next();
                self.parse_unl()
            }
            Token::IF => {
                self.tokens.next();
                self.parse_if()
            }
            Token::BSLASH => {
                self.tokens.next();
                match self.tokens.peek().unwrap_or(&Token::EOF) {
                    Token::LPAREN => {
                        self.tokens.next();
                        self.parse_lambda()
                    }
                    tok=>panic!("Expected Left Parenthesis(`(`) at lambda declaration, but found {:?} instead!",tok.string())
                }
            }
            _=>self.parse_unary()
        };

        loop {
            if let Some(Token::ID(id)) = self.tokens.peek() {
                if let Some(Postfix { lbp }) = self.postfix_table.get(id) {
                    if *lbp >= min_bp {
                        let op = *id;
                        self.tokens.next();

                        lhs = Expr::Application { func: Box::new(Expr::Identifier(op.to_string()+"p")), arg: Box::new(lhs) }
                    }
                }
            }
            
            match self.tokens.peek().unwrap_or(&Token::EOF){
                Token::LPAREN => {
                    if 200 < min_bp { break }
                    self.tokens.next();

                    match self.tokens.peek().unwrap_or(&Token::EOF) { 
                        &Token::RPAREN => {
                            self.tokens.next();
                            continue;
                        }
                        _=>()
                    };

                    loop {
                        let arg = self.parse_expression(0);

                        lhs = Expr::Application {
                            func: Box::new(lhs),
                            arg: Box::new(arg)
                        };

                        match self.tokens.peek().unwrap_or(&Token::EOF) {
                            &Token::COMMA => self.tokens.next(),
                            _=> break
                        };
                    }
                        
                    match self.tokens.peek().unwrap_or(&Token::EOF){
                        Token::RPAREN =>self.tokens.next(),
                        tok=>{ println!("{:?}",tok.string()); panic!("Unclosed Paretheses!")}
                    };

                    continue;
                }
                _=>()
            };

            let op = match self.tokens.peek().unwrap_or(&Token::EOF) {
                Token::ID(id) if self.infix_table.contains_key(id) => *id,
                _=> break
            };

            let Infix { lbp, rbp } = if let Some(infix) = self.infix_table.get(op) { infix } else { break };

            if *lbp < min_bp { break }

            self.tokens.next();

            let rhs = self.parse_expression(*rbp);

            match lhs {
                Expr::Literal(ref lit) => match lit {
                    Literal::None => {
                        match rhs {
                            Expr::Literal(ref lit) => match lit {
                                Literal::None => {
                                    lhs = Expr::Identifier(op.to_string());
                                    continue
                                }
                                _=>()
                            }
                            _=>()
                        }
                        lhs = Expr::Lambda{ param: "\\".to_string(), body: Box::new(Expr::Application{ func: Box::new(Expr::Application{ func: Box::new(Expr::Identifier(op.to_string())), arg: Box::new(Expr::Identifier("\\".to_string())) }), arg: Box::new(rhs) }) };
                        continue
                    }
                    _=>()
                }
                _=>()
            }
            match rhs {
                Expr::Literal(ref lit) => match lit {
                    Literal::None => {
                        lhs = Expr::Application { func: Box::new(Expr::Identifier(op.to_string())), arg: Box::new(lhs) };
                        continue
                    }
                    _=>()
                }
                _=>()
            }
            lhs = Expr::Application {func:Box::new(Expr::Application { func: Box::new(Expr::Identifier(op.to_string())), arg: Box::new(lhs) }), arg:Box::new(rhs) }
        }
        lhs
    }

    fn parse_statement(&mut self) -> Statement {
        let s = match self.tokens.peek().unwrap_or(&Token::EOF) {
            Token::SET => {
                self.tokens.next();
                Statement::Set(self.parse_set())
            }
            _=>{
                Statement::Expr(self.parse_expression(0))
            }
        };
        match self.tokens.peek().unwrap_or(&Token::EOF){
            Token::SEMI => { self.tokens.next(); s }
            tok=> panic!("Expected semicolon(`;`) at end of statement, but found {:?} instead!",tok.string())
        }
    }

    fn parse_tokens(&mut self) -> Vec<Statement> {
        let mut s: Vec<Statement> = vec![];
        while let Some(_) = self.tokens.peek(){
            s.push(self.parse_statement());
        }
        s
    }
}

fn parse<'a>(tokens: Peekable<impl Iterator<Item = Token<'a>>>) -> Vec<Statement>{
    let mut parser = Parser{
        tokens: tokens,
        prefix_table: HashMap::from([
            ("-", Prefix{ rbp:180 })
        ]),
        infix_table: HashMap::from([
            ("+", Infix{ lbp:60,rbp:61}),
            ("-", Infix{ lbp:60,rbp:61}),
            ("*", Infix{ lbp:65,rbp:66}),
            ("/", Infix{ lbp:65,rbp:66}),
            (".", Infix{ lbp:150,rbp:150}),//compose
            ("+>", Infix{ lbp:50,rbp:50 }),//cons
            (".^", Infix{ lbp:210,rbp:210})//repetition
        ]),
        postfix_table: HashMap::from([
            ("!", Postfix{ lbp: 90})//factorial
        ])
    };
    let p = parser.parse_tokens();
    println!("Program");
    for statement in p.iter(){
        match statement{
            Statement::Set(set) => {
                println!("{:?}=",set.id);
                print_expr(&set.expr, "", true);
                if let Some(inex) = &set.expr_in{ print_expr(&inex, "", true);}
            }
            Statement::Expr(expr) => {
                println!("Expression");
                print_expr(&expr, "", true);
            }
        }
    }
    p
}

#[allow(dead_code)]
fn print_expr(expr: &Expr, prefix: &str, is_last: bool) {
    let connector = if is_last { "└── " } else { "├── " };

    print!("{prefix}{connector}");

    match expr {
        Expr::Expr(exp) => {
            println!("Group");
            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_last { "    " } else { "│   " }
            );
            print_expr(exp, &new_prefix, true);
        }

        Expr::Application { func, arg } => {
            println!("Application");

            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_last { "    " } else { "│   " }
            );

            print_expr(func, &new_prefix, false);
            print_expr(arg, &new_prefix, true);
        }

        Expr::If{ cond, then, other} => {
            println!("If");

            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_last { "    " } else { "│   " }
            );

            print_expr(cond, &new_prefix, false);
            print_expr(then, &new_prefix, false);
            print_expr(other, &new_prefix, true);
        }

        Expr::Lambda { param, body } => {
            println!("Lambda");

            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_last { "    " } else { "│   " }
            );

            print_expr(&Expr::Identifier(param.clone()), &new_prefix, false);
            print_expr(body, &new_prefix, true);
        }

        Expr::Identifier(id) => {
            println!("Identifier:{id}");
        }

        Expr::Literal(lit) => match lit {
            Literal::None => println!("None"),

            Literal::Number(num) => match num {
                Number::Int(int) => println!("Integer:{int}"),
                Number::Float(float) => println!("Float:{float}"),
            },

            Literal::Char(c) => println!("String:{c}"),

            Literal::List(list) => match &**list {
                List::Fill { count, value } => {
                    println!("List:Fill");

                    let new_prefix = format!(
                        "{}{}",
                        prefix,
                        if is_last { "    " } else { "│   " }
                    );

                    print_expr(count, &new_prefix, false);
                    print_expr(value, &new_prefix, true);
                }

                   List::Range { begin, end, step } => {
                    println!("List:Range");

                    let new_prefix = format!(
                        "{}{}",
                        prefix,
                        if is_last { "    " } else { "│   " }
                    );

                    print_expr(begin, &new_prefix, false);
                    print_expr(end, &new_prefix, false);
                    print_expr(step, &new_prefix, true);
                }

                List::Values(_) => println!("List:Values"),
            },
        },
    }
}

#[derive(Clone)]
enum Value {
    Int(i64),
    Float(f64),
    Char(char),
    Cons{
        head: Box<Value>,
        tail: Box<Value>
    },
    Closure{
        p: String,
        b: Expr,
        env: HashMap<String,Value>
    },
    Native(Rc<dyn Fn(Value)->Value>),
    Nil
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(val) => f.debug_tuple("Int").field(val).finish(),
            Value::Float(val) => f.debug_tuple("Float").field(val).finish(),
            Value::Char(val) => f.debug_tuple("Char").field(val).finish(),
            
            Value::Cons { head, tail } => f.debug_struct("Cons")
                .field("head", head)
                .field("tail", tail)
                .finish(),
            Value::Closure { p, b, env } => f.debug_struct("Closure")
                .field("p", p)
                .field("b", b)
                .field("env", env)
                .finish(),
                
            Value::Native(_) => write!(f, "Native(<function>)"),
            
            Value::Nil => write!(f, "Nil"),
        }
    }
}

struct Interpreter {
    prog: Vec<Statement>,
    env: HashMap<String, Value>
}

impl Interpreter {

    fn cons(&self, vals: &Vec<Value>) -> Value {
        let mut left=Value::Nil;
        if vals.len() == 0 { return Value::Cons { head: Box::new(Value::Nil), tail: Box::new(Value::Nil) }}
        for i in vals {
            left = Value::Cons { head: Box::new(i.clone()), tail: Box::new(left) }
        }
        left
    }

    fn apply(&self, v1: Value, v2: Value) -> Value {
        match v1 {
            Value::Closure { p, b, mut env } => {
                env.insert(p, v2);
                self.eval(&env, &b)
            }
            Value::Native(f) => f(v2),
            _=> panic!("Expected a function for an application! {:?}",v1)
        }
    }

    fn eval(& self, env: & HashMap<String,Value>, expr: &Expr) -> Value{
        match expr {
            Expr::Identifier(id) => {
                if let Some(val) = env.get(id) {
                    val.clone()
                } else {
                    panic!("Variable {id} used while it wasn't in scope! Did you forget to declare it beforehand?")
                }
            }
            Expr::Literal(lit) => {
                match lit {
                    Literal::None => Value::Nil,
                    Literal::Char(c) => Value::Char(*c),
                    Literal::Number(num) => match num {
                        Number::Int(i) => Value::Int(*i),
                        Number::Float(f) => Value::Float(*f)
                    }
                    Literal::List(list) => match &**list {
                        List::Fill { count, value } => {
                            let c = match self.eval(env, &count) {
                                Value::Int(i) => i,
                                _=>panic!("Expected Integer type for count-based initialization!")
                            };
                            let v = self.eval(env, &value);
                            self.cons(&vec![v;c.try_into().unwrap()])
                        }
                        List::Range { begin, end, step } => {
                            match self.eval(env, &begin) {
                                Value::Int(i) => match self.eval(env, &end) {
                                    Value::Int(n)=> match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<n {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=t;
                                            }
                                            left
                                        }
                                        Value::Float(f)=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<n as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=f;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<n {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=c as i64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<n {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=1;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Float(f) => match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<f {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=t as f64;
                                            }
                                            left
                                        }
                                        Value::Float(l)=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<f as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=l;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<f as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=c as i64 as f64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<f {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=1.0;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Char(c) => match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=t;
                                            }
                                            left
                                        }
                                        Value::Float(f)=> {
                                            let mut cval = i as f64;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=f;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=c as i64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = i;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 {
                                                left = Value::Cons { head: Box::new(Value::Int(cval)), tail: Box::new(left) };
                                                cval+=1;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Nil=>panic!("Sorry, infinite lists are not valid at the moment, come back later to see if it's changed!"),
                                    _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                }
                                Value::Float(f) => match self.eval(env, &end){
                                    Value::Int(n)=> match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<n as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=t as f64;
                                            }
                                            left
                                        }
                                        Value::Float(f)=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<n as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=f;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<n as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=c as i64 as f64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<n as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=1.0;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Float(l) => match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<l {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=t as f64;
                                            }
                                            left
                                        }
                                        Value::Float(t)=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<f as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=t;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<l as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=c as i64 as f64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<l {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=1.0;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Char(c) => match self.eval(env, &step) {
                                        Value::Int(t)=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=t as f64;
                                            }
                                            left
                                        }
                                        Value::Float(f)=> {
                                            let mut cval = f as f64;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=f;
                                            }
                                            left

                                        }
                                        Value::Char(c)=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=c as i64 as f64;
                                            }
                                            left
                                        }
                                        Value::Nil=> {
                                            let mut cval = f;
                                            let mut left = Value::Nil;
                                            while cval<c as i64 as f64 {
                                                left = Value::Cons { head: Box::new(Value::Float(cval)), tail: Box::new(left) };
                                                cval+=1.0;
                                            }
                                            left
                                        }
                                        _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                    }
                                    Value::Nil=>panic!("Sorry, infinite lists are not valid at the moment, come back later to see if it's changed!"),
                                    _=>panic!("Expected a value convertable to a number for range-based initialization!")
                                },
                                Value::Char(c) => {
                                    match self.eval(env,&end) {
                                        Value::Char(h) => {
                                            let s = match self.eval(env,&step) {
                                                Value::Char(r) => r,
                                                Value::Int(n) => (n as u8).try_into().unwrap(),
                                                Value::Nil=>1 as char,
                                                _=>panic!("Char list must be incremented by an integer amount!")
                                            };
                                            let mut cval = c;
                                            let mut left = Value::Nil;
                                            while cval<h {
                                                left = Value::Cons { head: Box::new(Value::Char(cval)), tail: Box::new(left) };
                                                cval=(cval as u8 + s as u8) as char;
                                            }
                                             return left

                                        }
                                        _=>panic!("End value of a Char list must be a Char!")
                                    };
                                }
                                _=>panic!("Expected char, float, or int for range-based initialization!")
                            }
                        }
                        List::Values(v) => {
                            let mut vals: Vec<Value> = vec![];
                            for ex in v {
                                vals.push(self.eval(env, &ex));
                            }
                            self.cons(&vals)
                        }
                    }
                }
            }
            Expr::Application { func, arg } => {
                let f = self.eval(env, &**func);
                let a = self.eval(env, &**arg);
                self.apply(f,a)
            }
            Expr::If { cond, then, other } => {
                let c = self.eval(env, &**cond);
                let t = self.eval(env, &**then);
                let o = self.eval(env, &**other);
                match c {
                    Value::Char(h) => if h!='\0' { t } else { o }
                    Value::Cons { head, tail } => match *head {
                        Value::Nil => match *tail {
                            Value::Nil => o,
                            _=>t
                        }
                        _=>t
                    }
                    Value::Int(i) => if i>0 { t } else { o }
                    Value::Float(f) => if f>0.0 { t } else { o }
                    _=> panic!("Expected a condition!")
                }
            }
            Expr::Expr(e) => self.eval(env, &e),
            Expr::Lambda { param, body } => {
                Value::Closure { p: param.clone(), b: *body.clone(), env: env.clone() }
            }
        }
    }

    #[allow(dead_code,unused_variables)]
    fn set(&mut self, Set { id, expr, expr_in }: Set) -> Option<Value> {
        if let Some(e)=expr_in{
            let mut new=self.env.clone();
            new.insert(id, self.eval(&self.env, &e));
            Some(self.eval(&new, &e))
        } else {
            self.env.insert(id, self.eval(&self.env, &expr))
        }
    }
}

macro_rules! native_fn {
    ($arg:ident => $body:expr) => {
        Value::Native(std::rc::Rc::new(move |$arg: Value| {
            $body
        }))
    };

    ($arg:ident, $($rest:ident),+ => $body:expr) => {
        Value::Native(std::rc::Rc::new(move |$arg: Value| {
            let _captured = $arg.clone();
            native_fn!($($rest),+ => {
                let $arg = _captured.clone();
                $body
            })
        }))
    };
}

macro_rules! arithmetic_fn {
    ($a:expr, $b:expr, $op:tt) => {
        match ($a, $b) {
            (Value::Int(i), Value::Int(j)) => Value::Int(i $op j),
            (Value::Float(i), Value::Float(j)) => Value::Float(i $op j),
            (Value::Int(i), Value::Float(j)) => Value::Float((i as f64) $op j),
            (Value::Float(i), Value::Int(j)) => Value::Float(i $op (j as f64)),
            (Value::Char(c), Value::Int(i)) => Value::Char((c as u8 as u64 $op i as u64) as u8 as char),
            (Value::Char(c), Value::Char(ch)) => Value::Char((c as u8 as u64 $op ch as u8 as u64) as u8 as char),
            _ => panic!("Type Mismatch!"),
        }
    };
}

fn interpret(statements: Vec<Statement>){
    let mut interpreter = Interpreter{
        prog: statements,
        env: [
            (String::from("+"), native_fn!(a, b => arithmetic_fn!(a, b, +))),
            (String::from("-"), native_fn!(a, b => arithmetic_fn!(a, b, -))),
            (String::from("*"), native_fn!(a, b => arithmetic_fn!(a, b, *))),
            (String::from("/"), native_fn!(a, b => arithmetic_fn!(a, b, /))),
            (String::from("-u"), native_fn!(a => {
                match a {
                    Value::Int(i)=>Value::Int(-i),
                    Value::Float(f)=>Value::Float(-f),
                    _=>panic!("Type Mismatch!")
                }})),
            (String::from("!p"),native_fn!(a => {
                match a {
                    Value::Int(i)=>Value::Int((1..=i).product()),
                    _=>panic!("Type Mismatch!")
                }
            })),
            (String::from(".^"), native_fn!(a, b => {
                match a {
                    Value::Int(i)=> match b {
                        Value::Closure { p, b, env }=>{
                            let mut rhs = b.clone();
                            for _ in 1..i {
                                rhs = Expr::Application { func: Box::new(Expr::Lambda { param: p.clone(), body: Box::new(b.clone()) }), arg: Box::new(rhs) };
                            }
                            Value::Closure { p, b: rhs, env }
                        }
                        Value::Native(n) => {
                            let mut rhs = n.clone(); 
    
                            for _ in 1..i {
                                let current_f = rhs.clone();
                                let original_f = n.clone();
                                
                                rhs = std::rc::Rc::new(move |a: Value| {
                                    original_f(current_f(a))
                                });
                            }
                            
                            Value::Native(rhs)
                        }
                        _=>panic!("Type Mismatch! {:?}",b)
                    }
                    _=>panic!("Type Mismatch! {:?}",a)
                }
            }))
        ].into()
    };
    for i in 0..interpreter.prog.len(){
        let s=&interpreter.prog[i];
        match s{
            Statement::Expr(e) => {
                match interpreter.eval(&interpreter.env, e){
                    Value::Char(c)=>println!("Char: {}",c.escape_default()),
                    Value::Float(f)=>println!("Float: {f}"),
                    Value::Int(i)=>println!("Int: {i}"),
                    v=>panic!("ill do this later, Type: {:?}",v)
                }
            }
            Statement::Set(s) => {
                println!("Assigned {:?} = {:?}",s.id,s.expr);
                interpreter.set(s.clone());
            }
        }
    }
    
}