functional programming
implement tco
implement deforestation
continuation-passing style
implement map, filter, fold/reduce, find + whatever else is needed to eliminate loops
strong static typing
have more operators/builtins that do things
implement lambdas
implement optional(-o2, etc.) tail recursion transofrmation / accumulator introduction
use pratt parser preferably, trad. recursive descent or precedent climbing maybe
add hindley-miller

> program     -> statement*
> statement   -> expr | set SEMI
> expr        -> lambda | if | binary
> set         -> SET ID ASGN expr (IN expr)?
> lambda      -> BSLASH LPAREN? (ID (COMMA ID)* )? RPAREN? LBRACE expr(SEMI expr)* RBRACE (LBRACE expr(SEMI expr)* RBRACE)*
> if          -> BR LPAREN expr | set RPAREN LBRACE expr RBRACE LBRACE expr RBRACE
> binary      -> unary (OP unary)*
> unary       -> OP? primary | primary OP?
> primary     -> application | literal | LPAREN expr RPAREN
> application -> ID (LPAREN args RPAREN)*
> args        -> expr (COMMA expr)*
> literal     -> INT | FLOAT | STR | BOOL | LIST