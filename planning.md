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
> statement   -> expr SEMI
> expr        -> set | lambda | if | binary
> set         -> SET ID ASGN expr (IN expr)?
> lambda      -> BSLASH LPAREN? args? RPAREN? LBRACE? expr RBRACE? (LBRACE expr RBRACE)*
> if          -> BR LPAREN expr RPAREN LBRACE expr RBRACE LBRACE expr RBRACE
> binary      -> primary (OP primary)*
> primary     -> application | literal | LPAREN expr RPAREN
> application -> ID (LPAREN args? RPAREN)*
> args        -> expr (COMMA expr)*
> literal     -> INT | FLOAT | STR | BOOL | LIST