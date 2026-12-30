# C++ grammar (BNF)

Generated from the `bnf` blocks of the C++ working draft (`cplusplus/draft`, commit `250b53f`, 2026-12-28; sources `lex`, `basic`, `expr`, `stmt`, `dcl`, `module`, `class`, `over`, `temp`, `except`, `cpp`, plus the Annex "Grammar summary" additions). See [README.md](README.md) for the notation. As the draft says, this grammar accepts a superset of valid C++: disambiguation rules, access control and type rules weed out the rest.

## [lex.universal.char] Universal character names

```ebnf
n-char ::= /* any member of the translation character set except the right curly bracket or new-line character */
n-char-sequence ::= n-char n-char-sequence?
named-universal-character ::= '\\N{' n-char-sequence '}'
hex-quad ::= hexadecimal-digit hexadecimal-digit hexadecimal-digit hexadecimal-digit
simple-hexadecimal-digit-sequence ::= hexadecimal-digit simple-hexadecimal-digit-sequence?
universal-character-name ::= '\\u' hex-quad
                         | '\\U' hex-quad hex-quad
                         | '\\u{' simple-hexadecimal-digit-sequence '}'
                         | named-universal-character
```

## [lex.pptoken] Preprocessing tokens

```ebnf
preprocessing-token ::= header-name
                    | import-keyword
                    | module-keyword
                    | export-keyword
                    | identifier
                    | pp-number
                    | character-literal
                    | user-defined-character-literal
                    | string-literal
                    | user-defined-string-literal
                    | preprocessing-op-or-punc
                    | /* each non-whitespace character that cannot be one of the above */
```

## [lex.header] Header names

```ebnf
header-name ::= '<' h-char-sequence '>'
            | '"' q-char-sequence '"'
h-char-sequence ::= h-char h-char-sequence?
h-char ::= /* any member of the translation character set except new-line and greater-than sign */
q-char-sequence ::= q-char q-char-sequence?
q-char ::= /* any member of the translation character set except new-line and quotation mark */
```

## [lex.ppnumber] Preprocessing numbers

```ebnf
pp-number ::= digit
          | '.' digit
          | pp-number identifier-continue
          | pp-number '\'' digit
          | pp-number '\'' nondigit
          | pp-number 'e' sign
          | pp-number 'E' sign
          | pp-number 'p' sign
          | pp-number 'P' sign
          | pp-number '.'
```

## [lex.operators] Operators and punctuators

```ebnf
preprocessing-op-or-punc ::= preprocessing-operator
                         | operator-or-punctuator
preprocessing-operator ::= '#' | '##' | '%:' | '%:%:'
operator-or-punctuator ::= '{' | '}' | '[' | ']' | '(' | ')' | '[:' | ':]' | '<%' | '%>' | '<:' |
                           ':>' | ';' | ':' | '...' | '?' | '::' | '.' | '.*' | '->' | '->*' |
                           '^^' | '~' | '!' | '+' | '-' | '*' | '/' | '%' | '^' | '&' | '|' | '=' |
                           '+=' | '-=' | '*=' | '/=' | '%=' | '^=' | '&=' | '|=' | '==' | '!=' |
                           '<' | '>' | '<=' | '>=' | '<=>' | '&&' | '||' | '<<' | '>>' | '<<=' |
                           '>>=' | '++' | '--' | ',' | 'and' | 'or' | 'xor' | 'not' | 'bitand' |
                           'bitor' | 'compl' | 'and_eq' | 'or_eq' | 'xor_eq' | 'not_eq'
```

## [lex.token] Tokens

```ebnf
token ::= identifier
      | keyword
      | literal
      | header-name
      | operator-or-punctuator
```

## [lex.name] Identifiers

```ebnf
identifier ::= identifier-start
           | identifier identifier-continue
identifier-start ::= nondigit
                 | /* an element of the translation character set with the Unicode property XID_Start or the Unicode property ID_Compat_Math_Start */
identifier-continue ::= digit
                    | nondigit
                    | /* an element of the translation character set with the Unicode property XID_Continue or the Unicode property ID_Compat_Math_Continue */
nondigit ::= 'a' | 'b' | 'c' | 'd' | 'e' | 'f' | 'g' | 'h' | 'i' | 'j' | 'k' | 'l' | 'm' | 'n' |
             'o' | 'p' | 'q' | 'r' | 's' | 't' | 'u' | 'v' | 'w' | 'x' | 'y' | 'z' | 'A' | 'B' |
             'C' | 'D' | 'E' | 'F' | 'G' | 'H' | 'I' | 'J' | 'K' | 'L' | 'M' | 'N' | 'O' | 'P' |
             'Q' | 'R' | 'S' | 'T' | 'U' | 'V' | 'W' | 'X' | 'Y' | 'Z' | '_'
digit ::= '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9'
```

## [lex.key] Keywords

```ebnf
keyword ::= /* a reserved-word */ reserved-word
        | import-keyword
        | module-keyword
        | export-keyword
```

## [lex.key] Keywords

```ebnf
reserved-word ::= 'alignas' | 'alignof' | 'asm' | 'auto' | 'bool' | 'break' | 'case' | 'catch' |
                  'char' | 'char16_t' | 'char32_t' | 'char8_t' | 'class' | 'co_await' |
                  'co_return' | 'co_yield' | 'concept' | 'const' | 'const_cast' | 'consteval' |
                  'constexpr' | 'constinit' | 'continue' | 'contract_assert' | 'decltype' |
                  'default' | 'delete' | 'do' | 'double' | 'dynamic_cast' | 'else' | 'enum' |
                  'explicit' | 'export' | 'extern' | 'false' | 'float' | 'for' | 'friend' | 'goto' |
                  'if' | 'inline' | 'int' | 'long' | 'mutable' | 'namespace' | 'new' | 'noexcept' |
                  'nullptr' | 'operator' | 'private' | 'protected' | 'public' | 'register' |
                  'reinterpret_cast' | 'requires' | 'return' | 'short' | 'signed' | 'sizeof' |
                  'static' | 'static_assert' | 'static_cast' | 'struct' | 'switch' | 'template' |
                  'this' | 'thread_local' | 'throw' | 'true' | 'try' | 'typedef' | 'typeid' |
                  'typename' | 'union' | 'unsigned' | 'using' | 'virtual' | 'void' | 'volatile' |
                  'wchar_t' | 'while'
import-keyword ::= 'import' /* context-dependent: first token of a line, see [cpp.import] */
module-keyword ::= 'module' /* context-dependent, see [cpp.module] */
export-keyword ::= 'export' /* context-dependent, see [cpp.module] */
pp-token ::= preprocessing-token
```

## [lex.literal.kinds] Kinds of literals

```ebnf
literal ::= integer-literal
        | character-literal
        | floating-point-literal
        | string-literal
        | boolean-literal
        | pointer-literal
        | user-defined-literal
```

## [lex.icon] Integer literals

```ebnf
integer-literal ::= binary-literal integer-suffix?
                | octal-literal integer-suffix?
                | decimal-literal integer-suffix?
                | hexadecimal-literal integer-suffix?
binary-literal ::= '0b' binary-digit
               | '0B' binary-digit
               | binary-literal '\''? binary-digit
octal-literal ::= prefixed-octal-literal
              | unprefixed-octal-literal
unprefixed-octal-literal ::= '0'
                         | '0' '\''? octal-digit-sequence
prefixed-octal-literal ::= octal-prefix octal-digit-sequence
decimal-literal ::= nonzero-digit
                | decimal-literal '\''? digit
hexadecimal-literal ::= hexadecimal-prefix hexadecimal-digit-sequence
binary-digit ::= '0' | '1'
octal-digit ::= '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7'
nonzero-digit ::= '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9'
octal-prefix ::= '0o' | '0O'
hexadecimal-prefix ::= '0x' | '0X'
octal-digit-sequence ::= octal-digit
                     | octal-digit-sequence '\''? octal-digit
hexadecimal-digit-sequence ::= hexadecimal-digit
                           | hexadecimal-digit-sequence '\''? hexadecimal-digit
hexadecimal-digit ::= '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' | 'a' | 'b' | 'c' |
                      'd' | 'e' | 'f' | 'A' | 'B' | 'C' | 'D' | 'E' | 'F'
integer-suffix ::= unsigned-suffix long-suffix?
               | unsigned-suffix long-long-suffix?
               | unsigned-suffix size-suffix?
               | long-suffix unsigned-suffix?
               | long-long-suffix unsigned-suffix?
               | size-suffix unsigned-suffix?
unsigned-suffix ::= 'u' | 'U'
long-suffix ::= 'l' | 'L'
long-long-suffix ::= 'll' | 'LL'
size-suffix ::= 'z' | 'Z'
```

## [lex.ccon] Character literals

```ebnf
character-literal ::= encoding-prefix? '\'' c-char-sequence '\''
encoding-prefix ::= 'u8' | 'u' | 'U' | 'L'
c-char-sequence ::= c-char c-char-sequence?
c-char ::= basic-c-char
       | escape-sequence
       | universal-character-name
basic-c-char ::= /* any member of the translation character set except the apostrophe, */ /* reverse solidus, or new-line character */
escape-sequence ::= simple-escape-sequence
                | numeric-escape-sequence
                | conditional-escape-sequence
simple-escape-sequence ::= '\\' simple-escape-sequence-char
simple-escape-sequence-char ::= '\'' | '"' | '?' | 'a' | 'b' | 'f' | 'n' | 'r' | 't' | 'v'
numeric-escape-sequence ::= octal-escape-sequence
                        | hexadecimal-escape-sequence
simple-octal-digit-sequence ::= octal-digit simple-octal-digit-sequence?
octal-escape-sequence ::= '\\' octal-digit
                      | '\\' octal-digit octal-digit
                      | '\\' octal-digit octal-digit octal-digit
                      | '\\o{' simple-octal-digit-sequence '}'
hexadecimal-escape-sequence ::= '\\x' simple-hexadecimal-digit-sequence
                            | '\\x{' simple-hexadecimal-digit-sequence '}'
conditional-escape-sequence ::= '\\' conditional-escape-sequence-char
conditional-escape-sequence-char ::= /* any member of the basic character set that is not an */ octal-digit/* , a */ simple-escape-sequence-char/* , or the characters 'N', 'o', 'u', 'U', or 'x' */
```

## [lex.fcon] Floating-point literals

```ebnf
floating-point-literal ::= decimal-floating-point-literal
                       | hexadecimal-floating-point-literal
decimal-floating-point-literal ::= fractional-constant exponent-part? floating-point-suffix?
                               | digit-sequence exponent-part floating-point-suffix?
hexadecimal-floating-point-literal ::= hexadecimal-prefix hexadecimal-fractional-constant binary-exponent-part floating-point-suffix?
                                   | hexadecimal-prefix hexadecimal-digit-sequence binary-exponent-part floating-point-suffix?
fractional-constant ::= digit-sequence? '.' digit-sequence
                    | digit-sequence '.'
hexadecimal-fractional-constant ::= hexadecimal-digit-sequence? '.' hexadecimal-digit-sequence
                                | hexadecimal-digit-sequence '.'
exponent-part ::= 'e' sign? digit-sequence
              | 'E' sign? digit-sequence
binary-exponent-part ::= 'p' sign? digit-sequence
                     | 'P' sign? digit-sequence
sign ::= '+' | '-'
digit-sequence ::= digit
               | digit-sequence '\''? digit
floating-point-suffix ::= 'f' | 'l' | 'f16' | 'f32' | 'f64' | 'f128' | 'bf16' | 'F' | 'L' | 'F16' |
                          'F32' | 'F64' | 'F128' | 'BF16'
```

## [lex.string] String literals

```ebnf
string-literal ::= encoding-prefix? plain-string-literal
               | encoding-prefix? 'R' raw-string
plain-string-literal ::= '"' s-char-sequence? '"'
s-char-sequence ::= s-char s-char-sequence?
s-char ::= basic-s-char
       | escape-sequence
       | universal-character-name
basic-s-char ::= /* any member of the translation character set except the quotation mark, */ /* reverse solidus, or new-line character */
raw-string ::= '"' d-char-sequence? '(' r-char-sequence? ')' d-char-sequence? '"'
r-char-sequence ::= r-char r-char-sequence?
r-char ::= /* any member of the translation character set, except a right parenthesis followed by */ /* the initial d-char-sequence (which may be empty) followed by a quotation mark */
d-char-sequence ::= d-char d-char-sequence?
d-char ::= /* any member of the basic character set except: */ /* space, left parenthesis, right parenthesis, reverse solidus, */ /* character tabulation, line tabulation, form feed, and new-line */
```

## [lex.string.uneval] Unevaluated strings

```ebnf
unevaluated-string ::= string-literal
```

## [lex.bool] Boolean literals

```ebnf
boolean-literal ::= 'false'
                | 'true'
```

## [lex.nullptr] Pointer literals

```ebnf
pointer-literal ::= 'nullptr'
```

## [lex.ext] User-defined literals

```ebnf
user-defined-literal ::= user-defined-integer-literal
                     | user-defined-floating-point-literal
                     | user-defined-string-literal
                     | user-defined-character-literal
user-defined-integer-literal ::= decimal-literal ud-suffix
                             | octal-literal ud-suffix
                             | hexadecimal-literal ud-suffix
                             | binary-literal ud-suffix
user-defined-floating-point-literal ::= fractional-constant exponent-part? ud-suffix
                                    | digit-sequence exponent-part ud-suffix
                                    | hexadecimal-prefix hexadecimal-fractional-constant binary-exponent-part ud-suffix
                                    | hexadecimal-prefix hexadecimal-digit-sequence binary-exponent-part ud-suffix
user-defined-string-literal ::= string-literal ud-suffix
user-defined-character-literal ::= character-literal ud-suffix
ud-suffix ::= identifier
```

## [basic.splice] Splice specifiers

```ebnf
splice-specifier ::= '[:' constant-expression ':]'
splice-specialization-specifier ::= splice-specifier '<' template-argument-list? '>'
```

## [basic.link] Program and linkage

```ebnf
translation-unit ::= declaration-seq?
                 | global-module-fragment? module-declaration declaration-seq? private-module-fragment?
```

## [basic.contract.control] Control

```ebnf
assertion-control-specifier ::= '<' id-expression '>'
```

## [expr.prim.grammar] Grammar

```ebnf
primary-expression ::= literal
                   | 'this'
                   | '(' expression ')'
                   | id-expression
                   | lambda-expression
                   | fold-expression
                   | requires-expression
                   | splice-expression
```

## [expr.prim.id.general] General

```ebnf
id-expression ::= unqualified-id
              | qualified-id
              | pack-index-expression
```

## [expr.prim.id.unqual] Unqualified names

```ebnf
unqualified-id ::= identifier
               | operator-function-id
               | conversion-function-id
               | literal-operator-id
               | '~' type-name
               | '~' computed-type-specifier
               | template-id
```

## [expr.prim.id.qual] Qualified names

```ebnf
qualified-id ::= nested-name-specifier 'template'? unqualified-id
nested-name-specifier ::= '::'
                      | type-name '::'
                      | namespace-name '::'
                      | computed-type-specifier '::'
                      | splice-scope-specifier '::'
                      | nested-name-specifier identifier '::'
                      | nested-name-specifier 'template'? simple-template-id '::'
splice-scope-specifier ::= splice-specifier
                       | 'template'? splice-specialization-specifier
```

## [expr.prim.pack.index] Pack indexing expression

```ebnf
pack-index-expression ::= id-expression '...' '[' constant-expression ']'
```

## [expr.prim.lambda.general] General

```ebnf
lambda-expression ::= lambda-introducer attribute-specifier-seq? lambda-declarator compound-statement
                  | lambda-introducer '<' template-parameter-list '>' requires-clause? attribute-specifier-seq? lambda-declarator compound-statement
lambda-introducer ::= '[' lambda-capture? ']'
lambda-declarator ::= lambda-specifier-seq noexcept-specifier? attribute-specifier-seq? trailing-return-type? function-contract-specifier-seq?
                  | noexcept-specifier attribute-specifier-seq? trailing-return-type? function-contract-specifier-seq?
                  | trailing-return-type? function-contract-specifier-seq?
                  | '(' parameter-declaration-clause ')' lambda-specifier-seq? noexcept-specifier? attribute-specifier-seq? trailing-return-type? requires-clause? function-contract-specifier-seq?
lambda-specifier ::= 'consteval'
                 | 'constexpr'
                 | 'mutable'
                 | 'static'
lambda-specifier-seq ::= lambda-specifier lambda-specifier-seq?
```

## [expr.prim.lambda.capture] Captures

```ebnf
lambda-capture ::= capture-default
               | capture-list
               | capture-default ',' capture-list
capture-default ::= '&'
                | '='
capture-list ::= capture
             | capture-list ',' capture
capture ::= simple-capture
        | init-capture
simple-capture ::= identifier '...'?
               | '&' identifier '...'?
               | 'this'
               | '*' 'this'
init-capture ::= '...'? identifier initializer
             | '&' '...'? identifier initializer
```

## [expr.prim.fold] Fold expressions

```ebnf
fold-expression ::= '(' cast-expression fold-operator '...' ')'
                | '(' '...' fold-operator cast-expression ')'
                | '(' cast-expression fold-operator '...' fold-operator cast-expression ')'
fold-operator ::= '+' | '-' | '*' | '/' | '%' | '^' | '&' | '|' | '<<' | '>>' | '+=' | '-=' | '*=' |
                  '/=' | '%=' | '^=' | '&=' | '|=' | '<<=' | '>>=' | '=' | '==' | '!=' | '<' | '>' |
                  '<=' | '>=' | '&&' | '||' | ',' | '.*' | '->*'
```

## [expr.prim.req.general] General

```ebnf
requires-expression ::= 'requires' requirement-parameter-list? requirement-body
requirement-parameter-list ::= '(' parameter-declaration-clause ')'
requirement-body ::= '{' requirement-seq '}'
requirement-seq ::= requirement requirement-seq?
requirement ::= simple-requirement
            | type-requirement
            | compound-requirement
            | nested-requirement
```

## [expr.prim.req.simple] Simple requirements

```ebnf
simple-requirement ::= expression ';'
```

## [expr.prim.req.type] Type requirements

```ebnf
type-requirement ::= 'typename' nested-name-specifier? type-name ';'
                 | 'typename' splice-specifier ';'
                 | 'typename' splice-specialization-specifier ';'
```

## [expr.prim.req.compound] Compound requirements

```ebnf
compound-requirement ::= '{' expression '}' noexcept-specifier? return-type-requirement? ';'
return-type-requirement ::= '->' type-constraint
```

## [expr.prim.req.nested] Nested requirements

```ebnf
nested-requirement ::= 'requires' constraint-expression ';'
```

## [expr.prim.splice] Expression splicing

```ebnf
splice-expression ::= splice-specifier
                  | 'template' splice-specifier
                  | 'template' splice-specialization-specifier
```

## [expr.post.general] General

```ebnf
postfix-expression ::= primary-expression
                   | subscript-expression
                   | function-call-expression
                   | type-conversion-expression
                   | class-member-access-expression
                   | post-increment-expression
                   | post-decrement-expression
                   | dynamic-cast-expression
                   | static-cast-expression
                   | reinterpret-cast-expression
                   | const-cast-expression
                   | typeid-expression
expression-list ::= initializer-list
```

## [expr.sub] Subscripting

```ebnf
subscript-expression ::= postfix-expression '[' expression-list? ']'
```

## [expr.call] Function call

```ebnf
function-call-expression ::= postfix-expression '(' expression-list? ')'
```

## [expr.type.conv] Explicit type conversion (functional notation)

```ebnf
type-conversion-expression ::= simple-type-specifier '(' expression-list? ')'
                           | typename-specifier '(' expression-list? ')'
                           | simple-type-specifier braced-init-list
                           | typename-specifier braced-init-list
```

## [expr.ref] Class member access

```ebnf
class-member-access-expression ::= postfix-expression '.' 'template'? id-expression
                               | postfix-expression '.' splice-expression
                               | postfix-expression '->' 'template'? id-expression
                               | postfix-expression '->' splice-expression
```

## [expr.post.incr] Increment and decrement

```ebnf
post-increment-expression ::= postfix-expression '++'
post-decrement-expression ::= postfix-expression '--'
```

## [expr.dynamic.cast] Dynamic cast

```ebnf
dynamic-cast-expression ::= 'dynamic_cast' '<' type-id '>' '(' expression ')'
```

## [expr.typeid] Type identification

```ebnf
typeid-expression ::= 'typeid' '(' expression ')'
                  | 'typeid' '(' type-id ')'
```

## [expr.static.cast] Static cast

```ebnf
static-cast-expression ::= 'static_cast' '<' type-id '>' '(' expression ')'
```

## [expr.reinterpret.cast] Reinterpret cast

```ebnf
reinterpret-cast-expression ::= 'reinterpret_cast' '<' type-id '>' '(' expression ')'
```

## [expr.const.cast] Const cast

```ebnf
const-cast-expression ::= 'const_cast' '<' type-id '>' '(' expression ')'
```

## [expr.unary.general] General

```ebnf
unary-expression ::= postfix-expression
                 | unary-operator cast-expression
                 | '++' cast-expression
                 | '--' cast-expression
                 | await-expression
                 | 'sizeof' unary-expression
                 | 'sizeof' '(' nofun-type-id ')'
                 | 'sizeof' '...' '(' identifier ')'
                 | 'alignof' '(' nofun-type-id ')'
                 | noexcept-expression
                 | new-expression
                 | delete-expression
                 | reflect-expression
unary-operator ::= '*' | '&' | '+' | '-' | '!' | '~'
```

## [expr.await] Await

```ebnf
await-expression ::= 'co_await' cast-expression
```

## [expr.unary.noexcept] \tcode{noexcept

```ebnf
noexcept-expression ::= 'noexcept' '(' expression ')'
```

## [expr.new] New

```ebnf
new-expression ::= '::'? 'new' new-placement? new-type-id new-initializer?
               | '::'? 'new' new-placement? '(' nofun-type-id ')' new-initializer?
new-placement ::= '(' expression-list ')'
new-type-id ::= type-specifier-seq new-declarator?
new-declarator ::= ptr-operator new-declarator?
               | noptr-new-declarator
noptr-new-declarator ::= '[' expression? ']' attribute-specifier-seq?
                     | noptr-new-declarator '[' constant-expression ']' attribute-specifier-seq?
new-initializer ::= '(' expression-list? ')'
                | braced-init-list
```

## [expr.delete] Delete

```ebnf
delete-expression ::= '::'? 'delete' cast-expression
                  | '::'? 'delete' '[' ']' cast-expression
```

## [expr.reflect] The reflection operator

```ebnf
reflect-expression ::= '^^' '::'
                   | '^^' reflection-name
                   | '^^' type-id
                   | '^^' id-expression
reflection-name ::= nested-name-specifier? identifier
                | nested-name-specifier 'template' identifier
```

## [expr.cast] Explicit type conversion (cast notation)

```ebnf
cast-expression ::= unary-expression
                | '(' nofun-type-id ')' cast-expression
```

## [expr.mptr.oper] Pointer-to-member operators

```ebnf
pm-expression ::= cast-expression
              | pm-expression '.*' cast-expression
              | pm-expression '->*' cast-expression
```

## [expr.mul] Multiplicative operators

```ebnf
multiplicative-expression ::= pm-expression
                          | multiplicative-expression '*' pm-expression
                          | multiplicative-expression '/' pm-expression
                          | multiplicative-expression '%' pm-expression
```

## [expr.add] Additive operators

```ebnf
additive-expression ::= multiplicative-expression
                    | additive-expression '+' multiplicative-expression
                    | additive-expression '-' multiplicative-expression
```

## [expr.shift] Shift operators

```ebnf
shift-expression ::= additive-expression
                 | shift-expression '<<' additive-expression
                 | shift-expression '>>' additive-expression
```

## [expr.spaceship] Three-way comparison operator

```ebnf
compare-expression ::= shift-expression
                   | compare-expression '<=>' shift-expression
```

## [expr.rel] Relational operators

```ebnf
relational-expression ::= compare-expression
                      | relational-expression '<' compare-expression
                      | relational-expression '>' compare-expression
                      | relational-expression '<=' compare-expression
                      | relational-expression '>=' compare-expression
```

## [expr.eq] Equality operators

```ebnf
equality-expression ::= relational-expression
                    | equality-expression '==' relational-expression
                    | equality-expression '!=' relational-expression
```

## [expr.bit.and] Bitwise AND operator

```ebnf
and-expression ::= equality-expression
               | and-expression '&' equality-expression
```

## [expr.xor] Bitwise exclusive OR operator

```ebnf
exclusive-or-expression ::= and-expression
                        | exclusive-or-expression '^' and-expression
```

## [expr.or] Bitwise inclusive OR operator

```ebnf
inclusive-or-expression ::= exclusive-or-expression
                        | inclusive-or-expression '|' exclusive-or-expression
```

## [expr.log.and] Logical AND operator

```ebnf
logical-and-expression ::= inclusive-or-expression
                       | logical-and-expression '&&' inclusive-or-expression
```

## [expr.log.or] Logical OR operator

```ebnf
logical-or-expression ::= logical-and-expression
                      | logical-or-expression '||' logical-and-expression
```

## [expr.cond] Conditional operator

```ebnf
conditional-expression ::= logical-or-expression
                       | logical-or-expression '?' expression ':' assignment-expression
```

## [expr.yield] Yielding a value

```ebnf
yield-expression ::= 'co_yield' assignment-expression
                 | 'co_yield' braced-init-list
```

## [expr.throw] Throwing an exception

```ebnf
throw-expression ::= 'throw' assignment-expression?
```

## [expr.assign] Assignment and compound assignment operators

```ebnf
assignment-expression ::= conditional-expression
                      | yield-expression
                      | throw-expression
                      | logical-or-expression assignment-operator initializer-clause
assignment-operator ::= '=' | '*=' | '/=' | '%=' | '+=' | '-=' | '>>=' | '<<=' | '&=' | '^=' | '|='
```

## [expr.comma] Comma operator

```ebnf
expression ::= assignment-expression
           | expression ',' assignment-expression
```

## [expr.const.general] General

```ebnf
constant-expression ::= conditional-expression
```

## [stmt.pre] Preamble

```ebnf
statement ::= labeled-statement
          | attribute-specifier-seq? expression-statement
          | attribute-specifier-seq? compound-statement
          | attribute-specifier-seq? selection-statement
          | attribute-specifier-seq? iteration-statement
          | attribute-specifier-seq? expansion-statement
          | attribute-specifier-seq? jump-statement
          | attribute-specifier-seq? assertion-statement
          | declaration-statement
          | attribute-specifier-seq? try-block
init-statement ::= expression-statement
               | simple-declaration
               | alias-declaration
condition ::= expression
          | condition-declaration
condition-declaration ::= attribute-specifier-seq? decl-specifier-seq declarator brace-or-equal-initializer
                      | structured-binding-declaration initializer
for-range-declaration ::= attribute-specifier-seq? decl-specifier-seq declarator
                      | structured-binding-declaration
for-range-initializer ::= expr-or-braced-init-list
```

## [stmt.label] Label

```ebnf
label ::= attribute-specifier-seq? identifier ':'
      | attribute-specifier-seq? 'case' constant-expression ':'
      | attribute-specifier-seq? 'default' ':'
labeled-statement ::= label statement
```

## [stmt.expr] Expression statement

```ebnf
expression-statement ::= expression? ';'
```

## [stmt.block] Compound statement or block

```ebnf
compound-statement ::= '{' statement-seq? label-seq? '}'
statement-seq ::= statement statement-seq?
label-seq ::= label label-seq?
```

## [stmt.select.general] General

```ebnf
selection-statement ::= 'if' 'constexpr'? '(' init-statement? condition ')' statement
                    | 'if' 'constexpr'? '(' init-statement? condition ')' statement 'else' statement
                    | 'if' '!'? 'consteval' compound-statement
                    | 'if' '!'? 'consteval' compound-statement 'else' statement
                    | 'switch' '(' init-statement? condition ')' statement
```

## [stmt.iter.general] General

```ebnf
iteration-statement ::= 'while' '(' condition ')' statement
                    | 'do' statement 'while' '(' expression ')' ';'
                    | 'for' '(' init-statement condition? ';' expression? ')' statement
                    | 'for' '(' init-statement? for-range-declaration ':' for-range-initializer ')' statement
```

## [stmt.expand] Expansion statements

```ebnf
expansion-statement ::= 'template' 'for' '(' init-statement? for-range-declaration ':' expansion-initializer ')' compound-statement
expansion-initializer ::= expression
                      | expansion-init-list
expansion-init-list ::= '{' expression-list ','? '}'
                    | '{' '}'
```

## [stmt.jump.general] General

```ebnf
jump-statement ::= 'goto' identifier ';'
               | 'break' identifier? ';'
               | 'continue' identifier? ';'
               | 'return' expr-or-braced-init-list? ';'
               | coroutine-return-statement
```

## [stmt.return.coroutine] The \keyword{co_return

```ebnf
coroutine-return-statement ::= 'co_return' expr-or-braced-init-list? ';'
```

## [stmt.contract.assert] Assertion statement

```ebnf
assertion-statement ::= 'contract_assert' assertion-control-specifier? attribute-specifier-seq? '(' conditional-expression ')' ';'
```

## [stmt.dcl] Declaration statement

```ebnf
declaration-statement ::= block-declaration
```

## [dcl.pre] Preamble

```ebnf
declaration-seq ::= declaration declaration-seq?
declaration ::= name-declaration
            | special-declaration
name-declaration ::= block-declaration
                 | nodeclspec-function-declaration
                 | function-definition
                 | friend-type-declaration
                 | template-declaration
                 | deduction-guide
                 | linkage-specification
                 | namespace-definition
                 | empty-declaration
                 | attribute-declaration
                 | module-import-declaration
special-declaration ::= explicit-instantiation
                    | explicit-specialization
                    | export-declaration
block-declaration ::= simple-declaration
                  | asm-declaration
                  | namespace-alias-definition
                  | using-declaration
                  | using-enum-declaration
                  | using-directive
                  | static_assert-declaration
                  | consteval-block-declaration
                  | alias-declaration
                  | opaque-enum-declaration
nodeclspec-function-declaration ::= attribute-specifier-seq? declarator ';'
alias-declaration ::= 'using' identifier attribute-specifier-seq? '=' defining-type-id ';'
sb-identifier ::= '...'? identifier attribute-specifier-seq?
sb-identifier-list ::= sb-identifier
                   | sb-identifier-list ',' sb-identifier
structured-binding-declaration ::= attribute-specifier-seq? decl-specifier-seq ref-qualifier? '[' sb-identifier-list ']'
simple-declaration ::= decl-specifier-seq init-declarator-list? ';'
                   | attribute-specifier-seq decl-specifier-seq init-declarator-list ';'
                   | structured-binding-declaration initializer ';'
static_assert-message ::= unevaluated-string
                      | constant-expression
static_assert-declaration ::= 'static_assert' '(' constant-expression ')' ';'
                          | 'static_assert' '(' constant-expression ',' static_assert-message ')' ';'
consteval-block-declaration ::= 'consteval' compound-statement
empty-declaration ::= ';'
attribute-declaration ::= attribute-specifier-seq ';'
```

## [dcl.spec.general] General

```ebnf
decl-specifier ::= storage-class-specifier
               | defining-type-specifier
               | function-specifier
               | 'friend'
               | 'typedef'
               | 'constexpr'
               | 'consteval'
               | 'constinit'
               | 'inline'
decl-specifier-seq ::= decl-specifier attribute-specifier-seq?
                   | decl-specifier decl-specifier-seq
```

## [dcl.stc] Storage class specifiers

```ebnf
storage-class-specifier ::= 'static'
                        | 'thread_local'
                        | 'extern'
                        | 'mutable'
```

## [dcl.fct.spec] Function specifiers

```ebnf
function-specifier ::= 'virtual'
                   | explicit-specifier
explicit-specifier ::= 'explicit' '(' constant-expression ')'
                   | 'explicit'
```

## [dcl.typedef] The \keyword{typedef

```ebnf
typedef-name ::= identifier
             | simple-template-id
```

## [dcl.type.general] General

```ebnf
type-specifier ::= simple-type-specifier
               | elaborated-type-specifier
               | typename-specifier
               | cv-qualifier
type-specifier-seq ::= type-specifier attribute-specifier-seq?
                   | type-specifier type-specifier-seq
defining-type-specifier ::= type-specifier
                        | class-specifier
                        | enum-specifier
defining-type-specifier-seq ::= defining-type-specifier attribute-specifier-seq?
                            | defining-type-specifier defining-type-specifier-seq
```

## [dcl.type.simple] Simple type specifiers

```ebnf
simple-type-specifier ::= nested-name-specifier? type-name
                      | nested-name-specifier 'template' simple-template-id
                      | computed-type-specifier
                      | placeholder-type-specifier
                      | nested-name-specifier? simple-template-name
                      | pack-index-template-name
                      | 'char'
                      | 'char8_t'
                      | 'char16_t'
                      | 'char32_t'
                      | 'wchar_t'
                      | 'bool'
                      | 'short'
                      | 'int'
                      | 'long'
                      | 'signed'
                      | 'unsigned'
                      | 'float'
                      | 'double'
                      | 'void'
type-name ::= class-name
          | enum-name
          | typedef-name
computed-type-specifier ::= decltype-specifier
                        | pack-index-specifier
                        | splice-type-specifier
```

## [dcl.type.pack.index] Pack indexing specifier

```ebnf
pack-index-specifier ::= typedef-name '...' '[' constant-expression ']'
```

## [dcl.type.elab] Elaborated type specifiers

```ebnf
elaborated-type-specifier ::= class-key attribute-specifier-seq? nested-name-specifier? identifier
                          | class-key simple-template-id
                          | class-key nested-name-specifier 'template'? simple-template-id
                          | 'enum' nested-name-specifier? identifier
```

## [dcl.type.decltype] Decltype specifiers

```ebnf
decltype-specifier ::= 'decltype' '(' expression ')'
```

## [dcl.spec.auto.general] General

```ebnf
placeholder-type-specifier ::= type-constraint? 'auto'
                           | type-constraint? 'decltype' '(' 'auto' ')'
```

## [dcl.type.splice] Type splicing

```ebnf
splice-type-specifier ::= 'typename'? splice-specifier
                      | 'typename'? splice-specialization-specifier
```

## [dcl.decl.general] General

```ebnf
init-declarator-list ::= init-declarator
                     | init-declarator-list ',' init-declarator
init-declarator ::= declarator initializer
                | declarator requires-clause? function-contract-specifier-seq?
declarator ::= ptr-declarator
           | noptr-declarator parameters-and-qualifiers trailing-return-type
ptr-declarator ::= noptr-declarator
               | ptr-operator ptr-declarator
noptr-declarator ::= declarator-id attribute-specifier-seq?
                 | noptr-declarator parameters-and-qualifiers
                 | noptr-declarator '[' constant-expression? ']' attribute-specifier-seq?
                 | '(' ptr-declarator ')'
parameters-and-qualifiers ::= '(' parameter-declaration-clause ')' cv-qualifier-seq? ref-qualifier? noexcept-specifier? attribute-specifier-seq?
trailing-return-type ::= '->' nofun-type-id
ptr-operator ::= '*' attribute-specifier-seq? cv-qualifier-seq?
             | '&' attribute-specifier-seq?
             | '&&' attribute-specifier-seq?
             | nested-name-specifier '*' attribute-specifier-seq? cv-qualifier-seq?
cv-qualifier-seq ::= cv-qualifier cv-qualifier-seq?
cv-qualifier ::= 'const'
             | 'volatile'
ref-qualifier ::= '&'
              | '&&'
declarator-id ::= '...'? id-expression
```

## [dcl.name] Type names

```ebnf
nofun-type-id ::= type-specifier-seq nofun-declarator?
nofun-declarator ::= ptr-nofun-declarator
                 | noptr-nofun-declarator parameters-and-qualifiers trailing-return-type
ptr-nofun-declarator ::= noptr-nofun-declarator
                     | ptr-operator ptr-nofun-declarator?
noptr-nofun-declarator ::= noptr-nofun-declarator parameters-and-qualifiers
                       | noptr-nofun-declarator? '[' constant-expression? ']' attribute-specifier-seq?
                       | '(' ptr-nofun-declarator ')'
type-id ::= type-specifier-seq abstract-declarator?
defining-type-id ::= defining-type-specifier-seq abstract-declarator?
abstract-declarator ::= ptr-abstract-declarator
                    | noptr-abstract-declarator? parameters-and-qualifiers trailing-return-type
                    | abstract-pack-declarator
ptr-abstract-declarator ::= noptr-abstract-declarator
                        | ptr-operator ptr-abstract-declarator?
noptr-abstract-declarator ::= noptr-abstract-declarator? parameters-and-qualifiers
                          | noptr-abstract-declarator? '[' constant-expression? ']' attribute-specifier-seq?
                          | '(' ptr-abstract-declarator ')'
abstract-pack-declarator ::= noptr-abstract-pack-declarator
                         | ptr-operator abstract-pack-declarator
noptr-abstract-pack-declarator ::= noptr-abstract-pack-declarator parameters-and-qualifiers
                               | '...'
```

## [dcl.fct] Functions

```ebnf
parameter-declaration-clause ::= '...'
                             | parameter-declaration-list?
                             | parameter-declaration-list ',' '...'
                             | parameter-declaration-list '...'
parameter-declaration-list ::= parameter-declaration
                           | parameter-declaration-list ',' parameter-declaration
parameter-declaration ::= attribute-specifier-seq? 'this'? decl-specifier-seq declarator
                      | attribute-specifier-seq? decl-specifier-seq declarator '=' initializer-clause
                      | attribute-specifier-seq? 'this'? decl-specifier-seq abstract-declarator?
                      | attribute-specifier-seq? decl-specifier-seq abstract-declarator? '=' initializer-clause
```

## [dcl.contract.func] General

```ebnf
function-contract-specifier-seq ::= function-contract-specifier function-contract-specifier-seq?
function-contract-specifier ::= precondition-specifier
                            | postcondition-specifier
precondition-specifier ::= 'pre' assertion-control-specifier? attribute-specifier-seq? '(' conditional-expression ')'
postcondition-specifier ::= 'post' assertion-control-specifier? attribute-specifier-seq? '(' result-name-introducer? conditional-expression ')'
```

## [dcl.contract.res] Referring to the result object

```ebnf
attributed-identifier ::= identifier attribute-specifier-seq?
result-name-introducer ::= attributed-identifier ':'
```

## [dcl.init.general] General

```ebnf
initializer ::= brace-or-equal-initializer
            | '(' expression-list ')'
brace-or-equal-initializer ::= '=' initializer-clause
                           | braced-init-list
initializer-clause ::= assignment-expression
                   | braced-init-list
braced-init-list ::= '{' initializer-list ','? '}'
                 | '{' designated-initializer-list ','? '}'
                 | '{' '}'
initializer-list ::= initializer-clause '...'?
                 | initializer-list ',' initializer-clause '...'?
designated-only-initializer-list ::= designated-initializer-clause
                                 | designated-only-initializer-list ',' designated-initializer-clause
designated-initializer-list ::= designated-only-initializer-list
                            | initializer-list ',' designated-only-initializer-list
designated-initializer-clause ::= designator brace-or-equal-initializer
designator ::= '.' identifier
expr-or-braced-init-list ::= expression
                         | braced-init-list
```

## [dcl.fct.def.general] General

```ebnf
function-definition ::= attribute-specifier-seq? decl-specifier-seq? declarator virt-specifier-seq? function-contract-specifier-seq? function-body
                    | attribute-specifier-seq? decl-specifier-seq? declarator requires-clause function-contract-specifier-seq? function-body
function-body ::= ctor-initializer? compound-statement
              | function-try-block
              | '=' 'default' ';'
              | deleted-function-body
deleted-function-body ::= '=' 'delete' ';'
                      | '=' 'delete' '(' unevaluated-string ')' ';'
```

## [dcl.enum] Enumeration declarations

```ebnf
enum-name ::= identifier
enum-specifier ::= enum-head '{' enumerator-list? '}'
               | enum-head '{' enumerator-list ',' '}'
enum-head ::= enum-key attribute-specifier-seq? enum-head-name? enum-base?
enum-head-name ::= nested-name-specifier? identifier
opaque-enum-declaration ::= enum-key attribute-specifier-seq? enum-head-name enum-base? ';'
enum-key ::= 'enum'
         | 'enum' 'class'
         | 'enum' 'struct'
enum-base ::= ':' type-specifier-seq
enumerator-list ::= enumerator-definition
                | enumerator-list ',' enumerator-definition
enumerator-definition ::= enumerator
                      | enumerator '=' constant-expression
enumerator ::= identifier attribute-specifier-seq?
```

## [enum.udecl] The \tcode{using enum

```ebnf
using-enum-declaration ::= 'using' 'enum' using-enum-declarator ';'
using-enum-declarator ::= nested-name-specifier? identifier
                      | nested-name-specifier? simple-template-id
                      | splice-type-specifier
```

## [namespace.def.general] General

```ebnf
namespace-name ::= identifier
               | namespace-alias
namespace-definition ::= named-namespace-definition
                     | unnamed-namespace-definition
                     | nested-namespace-definition
named-namespace-definition ::= 'inline'? 'namespace' attribute-specifier-seq? identifier '{' namespace-body '}'
unnamed-namespace-definition ::= 'inline'? 'namespace' attribute-specifier-seq? '{' namespace-body '}'
nested-namespace-definition ::= 'namespace' enclosing-namespace-specifier '::' 'inline'? identifier '{' namespace-body '}'
enclosing-namespace-specifier ::= identifier
                              | enclosing-namespace-specifier '::' 'inline'? identifier
namespace-body ::= declaration-seq?
```

## [namespace.alias] Namespace alias

```ebnf
namespace-alias ::= identifier
namespace-alias-definition ::= 'namespace' identifier '=' qualified-namespace-specifier ';'
                           | 'namespace' identifier '=' splice-specifier ';'
qualified-namespace-specifier ::= nested-name-specifier? namespace-name
```

## [namespace.udir] Using namespace directive

```ebnf
using-directive ::= attribute-specifier-seq? 'using' 'namespace' nested-name-specifier? namespace-name ';'
                | attribute-specifier-seq? 'using' 'namespace' splice-specifier ';'
```

## [namespace.udecl] The \tcode{using

```ebnf
using-declaration ::= 'using' using-declarator-list ';'
using-declarator-list ::= using-declarator '...'?
                      | using-declarator-list ',' using-declarator '...'?
using-declarator ::= 'typename'? nested-name-specifier unqualified-id
```

## [dcl.asm] The \tcode{asm

```ebnf
asm-declaration ::= attribute-specifier-seq? 'asm' '(' balanced-token-seq ')' ';'
```

## [dcl.link] Linkage specifications

```ebnf
linkage-specification ::= 'extern' unevaluated-string '{' declaration-seq? '}'
                      | 'extern' unevaluated-string name-declaration
```

## [dcl.attr.grammar] Attribute syntax and semantics

```ebnf
attribute-specifier-seq ::= attribute-specifier attribute-specifier-seq?
attribute-specifier ::= '[' '[' attribute-using-prefix? attribute-list ']' ']'
                    | '[' '[' annotation-list ']' ']'
                    | alignment-specifier
alignment-specifier ::= 'alignas' '(' nofun-type-id '...'? ')'
                    | 'alignas' '(' constant-expression '...'? ')'
attribute-using-prefix ::= 'using' attribute-namespace ':'
attribute-list ::= attribute?
               | attribute-list ',' attribute?
               | attribute '...'
               | attribute-list ',' attribute '...'
annotation-list ::= annotation '...'?
                | annotation-list ',' annotation '...'?
attribute ::= attribute-token attribute-argument-clause?
annotation ::= '=' constant-expression
attribute-token ::= identifier
                | attribute-scoped-token
attribute-scoped-token ::= attribute-namespace '::' identifier
attribute-namespace ::= identifier
attribute-argument-clause ::= '(' balanced-token-seq? ')'
balanced-token-seq ::= balanced-token balanced-token-seq?
balanced-token ::= '(' balanced-token-seq? ')'
               | '[' balanced-token-seq? ']'
               | '{' balanced-token-seq? '}'
               | '[:' balanced-token-seq? ':]'
               | /* any token other than '(', ')', '[', ']', '{', '}', '[:', or ':]' */
```

## [module.unit] Module units and purviews

```ebnf
module-declaration ::= export-keyword? module-keyword module-name module-partition? attribute-specifier-seq? ';'
module-name ::= module-name-qualifier? identifier
module-partition ::= ':' module-name-qualifier? identifier
module-name-qualifier ::= identifier '.'
                      | module-name-qualifier identifier '.'
```

## [module.interface] Export declaration

```ebnf
export-declaration ::= 'export' name-declaration
                   | 'export' '{' declaration-seq? '}'
                   | export-keyword module-import-declaration
```

## [module.import] Import declaration

```ebnf
module-import-declaration ::= import-keyword module-name attribute-specifier-seq? ';'
                          | import-keyword module-partition attribute-specifier-seq? ';'
                          | import-keyword header-name attribute-specifier-seq? ';'
```

## [module.global.frag] Global module fragment

```ebnf
global-module-fragment ::= module-keyword ';' declaration-seq?
```

## [module.private.frag] Private module fragment

```ebnf
private-module-fragment ::= module-keyword ':' 'private' ';' declaration-seq?
```

## [class.pre] Preamble

```ebnf
class-name ::= identifier
           | simple-template-id
class-specifier ::= class-head '{' member-specification? '}'
class-head ::= class-key attribute-specifier-seq? class-head-name class-property-specifier-seq? base-clause?
           | class-key attribute-specifier-seq? base-clause?
class-head-name ::= nested-name-specifier? class-name
class-property-specifier-seq ::= class-property-specifier class-property-specifier-seq?
class-property-specifier ::= 'final'
class-key ::= 'class'
          | 'struct'
          | 'union'
```

## [class.mem.general] General

```ebnf
member-specification ::= member-declaration member-specification?
                     | access-specifier ':' member-specification?
member-declaration ::= attribute-specifier-seq? decl-specifier-seq? member-declarator-list? ';'
                   | function-definition
                   | friend-type-declaration
                   | using-declaration
                   | using-enum-declaration
                   | static_assert-declaration
                   | consteval-block-declaration
                   | template-declaration
                   | explicit-specialization
                   | deduction-guide
                   | alias-declaration
                   | opaque-enum-declaration
                   | empty-declaration
member-declarator-list ::= member-declarator
                       | member-declarator-list ',' member-declarator
member-declarator ::= declarator virt-specifier-seq? function-contract-specifier-seq? pure-specifier?
                  | declarator requires-clause function-contract-specifier-seq?
                  | declarator brace-or-equal-initializer
                  | identifier? attribute-specifier-seq? ':' constant-expression brace-or-equal-initializer?
virt-specifier-seq ::= virt-specifier virt-specifier-seq?
virt-specifier ::= 'override'
               | 'final'
pure-specifier ::= '=' '0'
friend-type-declaration ::= 'friend' friend-type-specifier-list ';'
friend-type-specifier-list ::= friend-type-specifier '...'?
                           | friend-type-specifier-list ',' friend-type-specifier '...'?
friend-type-specifier ::= simple-type-specifier
                      | elaborated-type-specifier
                      | typename-specifier
```

## [class.conv.fct] Conversion functions

```ebnf
conversion-function-id ::= 'operator' conversion-type-id
conversion-type-id ::= type-specifier-seq conversion-declarator?
conversion-declarator ::= ptr-operator conversion-declarator?
```

## [class.derived.general] General

```ebnf
base-clause ::= ':' base-specifier-list
base-specifier-list ::= base-specifier '...'?
                    | base-specifier-list ',' base-specifier '...'?
base-specifier ::= attribute-specifier-seq? class-or-decltype
               | attribute-specifier-seq? 'virtual' access-specifier? class-or-decltype
               | attribute-specifier-seq? access-specifier 'virtual'? class-or-decltype
class-or-decltype ::= nested-name-specifier? type-name
                  | nested-name-specifier 'template' simple-template-id
                  | computed-type-specifier
access-specifier ::= 'private'
                 | 'protected'
                 | 'public'
```

## [class.base.init] Initializing bases and members

```ebnf
ctor-initializer ::= ':' mem-initializer-list
mem-initializer-list ::= mem-initializer '...'?
                     | mem-initializer-list ',' mem-initializer '...'?
mem-initializer ::= mem-initializer-id '(' expression-list? ')'
                | mem-initializer-id braced-init-list
mem-initializer-id ::= class-or-decltype
                   | identifier
```

## [over.oper.general] General

```ebnf
operator-function-id ::= 'operator' operator
operator ::= 'new' | 'delete' | 'new[]' | 'delete[]' | 'co_await' | '()' | '[]' | '->' | '->*' |
             '~' | '!' | '+' | '-' | '*' | '/' | '%' | '^' | '&' | '|' | '=' | '+=' | '-=' | '*=' |
             '/=' | '%=' | '^=' | '&=' | '|=' | '==' | '!=' | '<' | '>' | '<=' | '>=' | '<=>' |
             '&&' | '||' | '<<' | '>>' | '<<=' | '>>=' | '++' | '--' | ','
```

## [over.literal] User-defined literals

```ebnf
literal-operator-id ::= 'operator' unevaluated-string identifier
                    | 'operator' user-defined-string-literal
```

## [temp.pre] Preamble

```ebnf
template-declaration ::= template-head declaration
                     | template-head concept-definition
template-head ::= 'template' '<' template-parameter-list '>' requires-clause?
template-parameter-list ::= template-parameter
                        | template-parameter-list ',' template-parameter
requires-clause ::= 'requires' constraint-logical-or-expression
constraint-logical-or-expression ::= constraint-logical-and-expression
                                 | constraint-logical-or-expression '||' constraint-logical-and-expression
constraint-logical-and-expression ::= primary-expression
                                  | constraint-logical-and-expression '&&' primary-expression
```

## [temp.param] Template parameters

```ebnf
template-parameter ::= type-parameter
                   | parameter-declaration
                   | type-tt-parameter
                   | variable-tt-parameter
                   | concept-tt-parameter
type-parameter ::= type-parameter-key '...'? identifier?
               | type-parameter-key identifier? '=' type-id
               | type-constraint '...'? identifier?
               | type-constraint identifier? '=' type-id
type-parameter-key ::= 'class'
                   | 'typename'
type-constraint ::= nested-name-specifier? concept-name
                | nested-name-specifier? concept-name '<' template-argument-list? '>'
type-tt-parameter ::= template-head type-parameter-key '...'? identifier?
                  | template-head type-parameter-key identifier? type-tt-parameter-default
type-tt-parameter-default ::= '=' nested-name-specifier? template-name
                          | '=' nested-name-specifier 'template' template-name
variable-tt-parameter ::= template-head 'auto' '...'? identifier?
                      | template-head 'auto' identifier? '=' nested-name-specifier? template-name
concept-tt-parameter ::= 'template' '<' template-parameter-list '>' 'concept' '...'? identifier?
                     | 'template' '<' template-parameter-list '>' 'concept' identifier? '=' nested-name-specifier? template-name
```

## [temp.names] Names of template specializations

```ebnf
simple-template-id ::= template-name '<' template-argument-list? '>'
template-id ::= simple-template-id
            | operator-function-id '<' template-argument-list? '>'
            | literal-operator-id '<' template-argument-list? '>'
template-name ::= simple-template-name
              | pack-index-template-name
pack-index-template-name ::= simple-template-name '...' '[' constant-expression ']'
simple-template-name ::= identifier
template-argument-list ::= template-argument '...'?
                       | template-argument-list ',' template-argument '...'?
template-argument ::= template-argument-name
                  | constant-expression
                  | type-id
                  | braced-init-list
template-argument-name ::= nested-name-specifier? identifier
                       | nested-name-specifier 'template' identifier
```

## [temp.constr.decl] Constrained declarations

```ebnf
constraint-expression ::= logical-or-expression
```

## [temp.deduct.guide] Deduction guides

```ebnf
deduction-guide ::= explicit-specifier? simple-template-name '(' parameter-declaration-clause ')' '->' simple-template-id requires-clause? ';'
```

## [temp.concept] Concept definitions

```ebnf
concept-definition ::= 'concept' concept-name attribute-specifier-seq? '=' constraint-expression ';'
concept-name ::= identifier
```

## [temp.res.general] General

```ebnf
typename-specifier ::= 'typename' nested-name-specifier identifier
                   | 'typename' nested-name-specifier 'template'? simple-template-id
```

## [temp.explicit] Explicit instantiation

```ebnf
explicit-instantiation ::= 'extern'? 'template' declaration
```

## [temp.expl.spec] Explicit specialization

```ebnf
explicit-specialization ::= 'template' '<' '>' declaration
```

## [except.pre] Preamble

```ebnf
try-block ::= 'try' compound-statement handler-seq
function-try-block ::= 'try' ctor-initializer? compound-statement handler-seq
handler-seq ::= handler handler-seq?
handler ::= 'catch' '(' exception-declaration ')' compound-statement
exception-declaration ::= attribute-specifier-seq? type-specifier-seq declarator
                      | attribute-specifier-seq? type-specifier-seq abstract-declarator?
                      | '...'
```

## [except.spec] Exception specifications

```ebnf
noexcept-specifier ::= 'noexcept' '(' constant-expression ')'
                   | 'noexcept'
```

## [cpp.pre] Preamble

```ebnf
preprocessing-file ::= group?
                   | module-file
module-file ::= line-directives? pp-global-module-fragment? pp-module group? pp-private-module-fragment?
pp-global-module-fragment ::= 'module' ';' new-line group?
pp-private-module-fragment ::= 'module' ':' 'private' ';' new-line group?
group ::= group-part
      | group group-part
group-part ::= control-line
           | if-section
           | text-line
           | '#' conditionally-supported-directive
control-line ::= '#' 'include' pp-tokens new-line
             | pp-import
             | '#' 'embed' pp-tokens new-line
             | '#' 'define' identifier replacement-list new-line
             | '#' 'define' identifier lparen identifier-list? ')' replacement-list new-line
             | '#' 'define' identifier lparen '...' ')' replacement-list new-line
             | '#' 'define' identifier lparen identifier-list ',' '...' ')' replacement-list new-line
             | '#' 'undef' identifier new-line
             | line-directive
             | '#' 'error' pp-tokens? new-line
             | '#' 'warning' pp-tokens? new-line
             | '#' 'pragma' pp-tokens? new-line
             | '#'new-line
line-directives ::= line-directive line-directives?
if-section ::= if-group elif-groups? else-group? endif-line
if-group ::= '#' 'if' constant-expression new-line group?
         | '#' 'ifdef' identifier new-line group?
         | '#' 'ifndef' identifier new-line group?
elif-groups ::= elif-group elif-groups?
elif-group ::= '#' 'elif' constant-expression new-line group?
           | '#' 'elifdef' identifier new-line group?
           | '#' 'elifndef' identifier new-line group?
else-group ::= '#' 'else' new-line group?
endif-line ::= '#' 'endif' new-line
text-line ::= pp-tokens? new-line
conditionally-supported-directive ::= pp-tokens new-line
lparen ::= /* a '(' character not immediately preceded by whitespace */
identifier-list ::= identifier
                | identifier-list ',' identifier
replacement-list ::= pp-tokens?
pp-tokens ::= preprocessing-token pp-tokens?
embed-parameter-seq ::= embed-parameter embed-parameter-seq?
embed-parameter ::= embed-standard-parameter
                | embed-prefixed-parameter
embed-standard-parameter ::= 'limit' '(' pp-balanced-token-seq ')'
                         | 'offset' '(' pp-balanced-token-seq ')'
                         | 'prefix' '(' pp-balanced-token-seq? ')'
                         | 'suffix' '(' pp-balanced-token-seq? ')'
                         | 'if_empty' '(' pp-balanced-token-seq? ')'
embed-prefixed-parameter ::= identifier :: identifier
                         | identifier :: identifier '(' pp-balanced-token-seq? ')'
pp-balanced-token-seq ::= pp-balanced-token pp-balanced-token-seq?
pp-balanced-token ::= '(' pp-balanced-token-seq? ')'
                  | '[' pp-balanced-token-seq? ']'
                  | '{' pp-balanced-token-seq? '}'
                  | /* any */ pp-token /* except: */ /* parenthesis (left parenthesis and right parenthesis), */ /* bracket (left square bracket and right square bracket), or */ /* brace (left curly bracket and right curly bracket). */
new-line ::= /* the new-line character */
```

## [cpp.cond] Conditional inclusion

```ebnf
defined-macro-expression ::= 'defined' identifier
                         | 'defined' '(' identifier ')'
h-preprocessing-token ::= /* any preprocessing-token other than '>' */
h-pp-tokens ::= h-preprocessing-token h-pp-tokens?
header-name-tokens ::= plain-string-literal
                   | '<' h-pp-tokens '>'
has-include-expression ::= '__has_include' '(' header-name ')'
                       | '__has_include' '(' header-name-tokens ')'
has-embed-expression ::= '__has_embed' '(' header-name pp-balanced-token-seq? ')'
                     | '__has_embed' '(' header-name-tokens pp-balanced-token-seq? ')'
has-attribute-expression ::= '__has_cpp_attribute' '(' pp-tokens ')'
```

## [cpp.module] Module directive

```ebnf
pp-module ::= 'export'? 'module' pp-tokens? new-line
```

## [cpp.import] Header unit importation

```ebnf
pp-import ::= 'export'? 'import' header-name pp-tokens? ';' new-line
          | 'export'? 'import' header-name-tokens pp-tokens? ';' new-line
          | 'export'? 'import' pp-tokens ';' new-line
```

## [cpp.subst] Argument substitution

```ebnf
va-opt-replacement ::= '__VA_OPT__' '(' pp-tokens? ')'
```

## [cpp.line] Line control

```ebnf
line-directive ::= '#' 'line' pp-tokens new-line
```
