---
number headings: auto, first-level 1, max 6, 1.1
---
# 1 Principle Idea
As a base the project will be a C compiler, for a subset of C as doing a compiler for the entire language would be too large of a scope. The compiler will be for a target architecture, this target architecture will be fully chosen later once the the compiler up to the intermediate representation has been developed.

# 2 Language


# 3 Developing the Compiler
For initial identifying in how the development will be done, the compilation will be done on the C file [[BasicAdd.c]].

```c
int main() {
	return 1 + 1;
}
```

Below is an image obtained from "Compilers Principles, Techniques and Tools"[^1] detailing the phases of a compiler. These phases will be followed for development.

![[CompilerPhases.png|Phases of a compiler  |487]]

## 3.1 Lexical Analyser
**Token** - A pair with token name and an optional attribute  ```⟨ token-name, attribute-value ⟩```
**Pattern** - Description of the form that the lexemes of a token may take
**Lexeme** - Sequence of characters that match the pattern of a token

### 3.1.1 Output of the Lexer

### 3.1.2 Converting from Lexemes to Tokens
Here the program will be read and the characters will be grouped into lexemes, a lexeme is a sequence of characters that match the pattern for a token. Each lexeme will have a token produced from it in the following form:
```⟨ token-name, attribute-value ⟩```[^1] 
The attribute value is optional.

So [[BasicAdd.c]] will become:
```
⟨ int ⟩ ⟨ id, 0 ⟩ ⟨ { ⟩
	⟨ return ⟩ ⟨ number, 1 ⟩ ⟨ + ⟩ ⟨ number, 1 ⟩
⟨ } ⟩
```

When a pattern can have multiple lexemes matching to it, an attribute is used as additional information. An example of this is the pattern for a function name or a variable name, e.g.  the ```id``` where the attribute is a pointer to an entry in the symbol table, or ```number```where the attribute is the value of the number.

### 3.1.3 Errors during lexical Analysis
At this stage the lexer will be unable to identify some errors as if e.g. `return`is mispelt as `retrun` the lexer will take it as an `id` instead. This kind of error will be handled by the parser instead. 

However, there may be cases where the lexer will be unable to match a lexeme to a pattern e.g. the lexeme is `*!` in this case there are 4 options available[^1]:
1. Delete one character from the remaining input
2. Insert a missing character into the remaining input
3. Replace a character by another character into the remaining input
4. Transpose two adjacent characters.

A common strategy is to find the smallest number of operations needed to continue, however this can take a long time. (Could potentially expand on this and see if I can make my own version of this).

Match to error token?
### 3.1.4 Input Buffering
When building a lexer it is important to look ahead when analysing lexemes so that "\==" doesn't get matched to "=".

### 3.1.5 Other Jobs the Lexical Analyser may do
The lexical analyser is part of the compiler so will need to do extra jobs befor compiling such as:
- Stripping out comments and whitespace
- Keeping track of the number of new lines, so that a compiler error can be asspcoated to a line
	- One way to do this is to keep a copy of the source so that error messages can be inseted into the copy

These are called "Scanning" and are part of the process, this is done before lexical analysis

### 3.1.6 Symbol Table
A symbol table is a datastructure storing information about the symbol. Symbol tables usually need to support the same identifier appearing multiple times. Each scope will have it's own declared symbol table. 

Some approaches seem to begin to implement the symbol table in the lexical analysis phase[^1] however other implemetnations implement the symbol table starting in the Semantic Analysis phase[^2] 

The advantage of doing the symbol table in the Semantic Analysis phase is that there will be less problems with ownership in rust (or I am being lazy and leaving the problem to future me).

However, if we do this the identifier names still need to be stored so that they can be used in the symbol table later.

#### 3.1.6.1 Scopes
Each scope will have its own symbol table - how can I keep track of this

### 3.1.7 Symbol Tables in Rust
The symbol table could be an array of a structs, some implemntations use hash tables
```Rust
struct SymbolTableEntry {
	// Info here
	cType : CType,
}

struct SymbolTableNode {
	entries : HashMap<String, SymbolTableEntry>,
	parent_scope : Option<&SymbolTymbolTableNode>
}
```

for the type to be something we must have an enum for types that are implemented

```Rust
enum CType {
	INT,
}
```
### 3.1.8 Representing a Token in Rust
The type of the Token should be an enum and the token itself should be stored in the struct, the maybe type may be worth considering. 

The `AttributeValue` should be a `union` because a Token can only be of one type therefore the `AttributrValue` shoulf only be of one tyoe (obviously).
```rust
pub enum TokenCategory {
	NUMBER,
	RETURN,
	IDENTIFIER,
	KEYWORD_INT,
	PLUS,
	SEMI_COLON,
	LEFT_CURLY_BRACE,
	RIGHT_CURLY_BRACE,
}

pub union AttributeValue {
	int_val : i32,
}

pub struct Token {
	category : TokenCategory,
	attribute_value : Option<AttributeValue>,
	symbol_table_entry : Option<&SymbolTableEntry> // Only if using symbol table in 
}
```

Also shared reference 

### 3.1.9 Stream Output vs Array Output
Stream output would return tokens as the program runs with functions to get the next token being called by the parser when needed. Array output would put the tokens into a whole array and then the parser would run using the entire array.

A stream would have less memory usage and if there is an error the parser would not have to parse every line. 

Array could be made for testing purposes

### 3.1.10 Avoiding matching if as an identifier
Keywords such as if and return risk being matched to an identifier instead of their actual token. To avoid this when an alphanumeric character is read the entire

### 3.1.11 How I Actually Implemented the Lexer (V0.1.0)

#### 3.1.11.1 Token Category
The Token Category Enum is the same except that modified it to match Rust standard of CamelCase for enums
```Rust
#[derive(Debug, Hash, PartialEq, Eq)]
pub enum TokenCategory {
    Number,
    KeywordReturn,
    Identifier,
    KeywordInt,
    Plus,
    SemiColon,
    LeftCurlyBrace,
    RightCurlyBrace,
    LeftBracket,
    RightBracket,
    Eof,
    TokenError, // If token is invalid
}
```
`TokenError` is not currently used as it will be used later for further error handling. `#[derive(Debug, Hash, PartialEq, Eq)]`was used putting the tokens in a hash table for my initial idea of using regex but this is no longer needed.

#### 3.1.11.2 Token Struct
```Rust
#[derive(Debug)]
pub struct Token {
    pub category: TokenCategory,
    pub attribute_value: Option<String>,
}
```
Same except I went with creating the symbol table later on so I removed the pointer to that the attribute_value now contains the lexeme of the identifier or value of a token.

`#[derive(debug)]` Allows the variables of the type `Token` to be printed, mostly useful for debugging.
#### 3.1.11.3 Lexer Implementation

```Rust
pub struct Lexer<'a> {
    input_file: &'a str,
    char_iterator: Peekable<Chars<'a>>,
    // matches: HashMap<TokenCategory, Regex>,
}

impl<'a> Lexer<'a> {
    pub fn new(input_file: &'a str) -> Self {
        let lexer = Lexer {
            input_file,
            char_iterator: input_file.chars().peekable(),
        };

        return lexer;
    }

    pub fn print_input(&mut self) {
        println!("{}", self.input_file);
    }

....
}
```
The Lexer is implemented as a struct allowing for multiple instances of the lexer to be used. The `char_iterator` field is used as a pointer to the current character that is being looked at. The `print_input` function is used for debugging purposes.

```Rust
pub fn get_next_token(&mut self) -> Token {
	use TokenCategory::*;
	let mut cur_lexeme = String::from("");
	let mut token = Token {
		category: TokenError,
		attribute_value: None,
	};

	// find next non whitespace
	while self.char_iterator.peek().map_or(false, |c| c.is_whitespace()) {
		self.char_iterator.next();
	}

	if self.char_iterator.peek().is_none() {
		token.category = Eof;
		return token;
	}

	let first_char = self.char_iterator.next().unwrap();
	cur_lexeme.push(first_char);

	if first_char.is_alphabetic() {
		return self.possible_identifier_state(token, cur_lexeme);
		
	} else if first_char.is_digit(10) {
		return self.number_state(token, cur_lexeme)
	}

	match cur_lexeme.as_str() {
		"}" => token.category = RightCurlyBrace,
		"{" => token.category = LeftCurlyBrace,
		";" => token.category = SemiColon,
		"+" => token.category = Plus,
		")" => token.category = RightBracket,
		"(" => token.category = LeftBracket,
		_   => eprintln!("Error! Unexpected token {} on line n", cur_lexeme),                     
	}
	return token;
}
```

Tokens will be sent via a stream and the parser can call `get_next_token`when needed. To determine the `category`of a token a state machine is implemented. To find the start of a token the `char_iterator`will change the character it is pointing at until it reaches a non-whitespace character or `EOF`(when `self.char_iterator.peek()`returns `None`).

Once a non-whitespace character is found we check if this character is alphabetic (this might need to change in case I want it to compile for non latin languages, but also why would I want to do that?) or a digit. If the character is alphabetic the `possible_identifier_state`will be called, or if the character is a digit the `number_state` will be called.

```Rust
fn possible_identifier_state(&mut self, mut token: Token, mut cur_lexeme: String) -> Token {
	while self.char_iterator.peek().map_or(false, |c| c.is_alphanumeric()) {
		cur_lexeme.push(self.char_iterator.next().unwrap());
	}

	match cur_lexeme.as_str() {
		"int" => token.category = TokenCategory::KeywordInt,
		"return" => token.category = TokenCategory::KeywordReturn,
		_ => { 
			token.category = TokenCategory::Identifier;
			token.attribute_value = Some(cur_lexeme);
		},
	}
	
	return token
}
```

The `possible_identifer_state` attempts to finish the rest of the lexeme by pushing to the the lexeme until it finds a character that is not alpha numeric (as an identifier can contain both digits). No error will be returned if it encounters a non alphanumeric character before a whitespace as cases like `x+1` should be valid. Once the full lexeme has been identified we attempt to match the current lexeme to `"int"` or `"return"` and then to the appropriate category. In the case the lexeme matches to neither it will set the `category`to `Identifier` and the `attribute_value` will be set to the lexeme.

It is important to note that by passing the `token` and `cur_lexeme` to this function they are no longer owned by `get_next_token` and are now owned by the current state so it is importent to return `token` so that ownership can be transffered back or immediatly returned. Yay rust ownership that I understand slightly :)

```Rust
fn number_state(&mut self, mut token: Token, mut cur_lexeme: String) -> Token {
	while self.char_iterator.peek().map_or(false, |c| c.is_digit(10)) {
		 cur_lexeme.push(self.char_iterator.next().unwrap());
	}
	if self.char_iterator.peek().map_or(false, |c| c.is_alphabetic()) {
		// Error state : e.g. 1011aaaa is not valid
		cur_lexeme.push(self.char_iterator.next().unwrap());
		eprintln!("Error on line n (line numbers not implemented): {}", cur_lexeme);
		process::exit(1);
	}
	token.category = TokenCategory::Number;
	token.attribute_value = Some(cur_lexeme);
	return token
}
```

Unlike the `possible_identifier_state` the `number_state` assumes that the token will definitely be a number, currently it only checks for alphabet numbers and throws an error if it is, later when floats are involved will check for multiple decimal places.

### 3.1.12 Tests
The tests can be run using `cargo run --bin c_lexer ../examples/<file-name>`
#### 3.1.12.1 Test 1 - Run Correctly on BasicAdd.c (Passed)
In the image below we can see the output that is as expected.
![[BasicAddLexerPass.png|177]]

#### 3.1.12.2 Test 2 - `inti` (Passed)
```C
int inti() {
    return 1 + 1;
}
```
`inti` should be detected as an `Identifier` and not a `KeywordInt`.  In the image below we can see that we get the desired result of `inti` being correctly tokenised to an Identifier.
![[InitiLexerPass.png|282]]


#### 3.1.12.3 Test 3 - `123123a` (Passed)
The lexer should reject `123123a` as this is not a valid token and therefore should report an error The expected result is error on line 2
```C
int main() {
    return 123123a + 1;
}
```
As expected an error is detected on line 2
![[123123aLexerErrorPass.png|337]]

#### 3.1.12.4 Test 4 -  `$` (Passed)
The lexer should reject `$` as it is not a valid lexeme for a token and should therefore report an error. Should raise an error on line 2.
```C
int main() {
    return 1 $ + 1;
}
```
![[UnexpectedLexemePass.png|333]]

#### 3.1.12.5 Test 5 - Accept Identifier with Underscore (Passed)
The lexer should accept an identifier with an underscore e.g. `main_underscore`.
```C
int main_underscore() {
    return 1 + 1;
}
```
![[UnderscoreIdentifierLexerPass.png|292]]
#### 3.1.12.6 Test 6 - No Space Between Plus (Passed)
```C
int main() {
    return 1+1;
}
```
The lexer should read `1+1` as 3 separate tokens.
![[SpereatedAddLexerPass.png|281]]

#### 3.1.12.7 Test 7 - Line number correctly tracked for errors (Passed)
```C



void main() {
    @
}
```
This should raise an error on line 5.
![[LineNumberErrorLexerPass2.png|353]]
### 3.1.13 V0.1.1 Update
Rename `TokenCategory` to `Token` and have `Token` be contain other enums for different categories, and hold a value if needed (e.g. in `DecimalConstant` and `Identifier`, add lexing  for `typedef` and assignment operations. This new `Token` matches ISO grammar better and will hopefully allow for a smoother transition into parsing.

The token struct is removed as it is unnecessary as an enum can store values when needed. So no need for an extra data structure.
```Rust
#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Constant(Constants),
    Identifier(String),
    Punctuator(Punctuators),
    Eof,
    Keyword(Keywords),
    TokenError, // If token is invalid
}

#[derive(Debug,PartialEq, Eq)]
pub enum Keywords {
   Typedef,
   Int,
   Return,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Constants {
    Integer(IntegerConstant), // Future would have floating enumeration etc..
}

#[derive(Debug, PartialEq, Eq)]
pub enum IntegerConstant {
    DecimalConstant(u128),
    // Future has otpionl integer suffix
}

#[derive(Debug, PartialEq, Eq)]
pub enum Punctuators {   
    Plus,
    SemiColon,
    LeftCurlyBrace,
    RightCurlyBrace,
    LeftBracket,
    RightBracket,
    Equals,
}
```

Below is a sample output result for the example `TypeDefAdd.c`
![[TypeDefAddLexerRes.png|246]]

Code that was lexed:
```C
typedef int Newint;

int main() {
    Newint add = 1 + 1;
    return add;
}
```

### 3.1.14 V0.1.2 Update
On the 27th of December the lexer was updated to include line numbers. Line numbers are tracked with a field in the struct and is implemented every time a new line character is found. Tracking line numbers will allow for better error communication
![[LineNumberErrorLexerPass.png|393]]

## 3.2 Syntax Analyser
The phase where we use the parser.
### 3.2.1 Defining the Grammar
The grammar defined here will be adapted from section A.13 of The C Programming Language (2nd Edition)[^3], and A.3 of ISO working draft. (Note to self should probably refer to this for tokens as well). 
- I also should have just done this all in one go, doing this one by one for what I need is a bit of a nightmare, on the plus side it is good practice
	- Why did I not ask AI to do this for me instead? Because that's boring :)
- I would research if there is a better way to do this but I am on a plane
- There are also a few extras because testing would be useless otherwise


```EBNF
(*External definitions*)
<translation-unit> ::= <external-declaration> | <translation-unit> <external-declaration>
<external-declaration> ::= <function-definition> | <declaration>
<function-definition> ::= <declaration-specifiers> <declarator> <function-body>
<function-body> ::= <compound-statement>

(*Expressions*)
<primary-expression> ::= <identifier> | <constant> | "(" <expression> ")"
<postfix-expression> ::= <primary-expression> | <postfix-expression> "(" ")" 
<unary-expression> ::= <postfix-expression>
<cast-expression> ::= <unary-expression> 
<multiplicative-expression> ::= <cast-expression>
<additive-expression> ::= <multiplicative-expression> | <additive-expression> "+" <multiplicative-expression>
<shift-expression> ::= <additive-expression>
<relational-expression> ::= <shift-expression>
<equality-expression> ::= <relational-expression>
<AND-expression> ::= <equality-expression>
<exclusive-OR-expression> ::= <AND-expression>
<inclusive-OR-expression> ::= <exclusive-OR-expression>
<logical-AND-expression> ::= <inclusive-OR-expression>
<logical-OR-expression> ::= <logical-AND-expression>
<conditional-expression> ::= <logical-OR-expression>
<assignment-expression> ::= <conditional-expression> | <unary-expression> <assignment-operator> <assignment-expression>
<assignment-operator> ::= "=" 
<expression> ::= <assignment-expression>

(*Declarators*)
<declaration> ::= <declaration-specifiers> <init-declarator-list> ";"
<declaration-specifiers> ::= <declaration-specifier> | <declaration-specifier> <declaration-specifiers>
<declaration-specifier> ::= <storage-class-specifier> | <type-specifier-qualifier>
<init-declarator-list> ::= <init-declarator> | <init-declarator-list> "," <init-declarator>
<init-declarator> ::= <declarator> | <declarator> "=" <initializer>
<type-specifier-qualifier> ::= <type-specifier>
<storage-class-specifier> ::= typedef
<type-specifier> ::= void | int | <typedef-name>
<declarator> ::= <direct-declarator>
<direct-declarator> ::= "(" <declarator> ")" | <identifier> | <function-declarator>
<function-declarator> ::= <direct-declarator> "(" ")" | <direct-declarator> "(" <parameter-type-list> ")"
<parameter-type-list> ::= <parameter-list>
<parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>
<parameter-declaration> ::= <declaration-specifiers> <declaration>
<typedef-name> ::= <identifier>
<initializer> ::= <assignment-expression>

(*Statements*)
<unlabeled-statement> ::= <expression-statement> | <jump-statement>
<compound-statement> ::= "{" <block-item-list> "}" | "{" "}"
<block-item-list> ::= <block-item> | <block-item-list> <block-item>
<block-item> ::= <declaration> | <unlabeled-statement>
<expression-statement> ::= <expression> ";" | ";"
<jump-statement> ::= "return" ";" | "return" <expression> ";"
```

#### 3.2.1.1 Grammar Update 27.12.2026
I am reducing the grammar to be less parallel to the C ISO in order to make development less cumbersome.
```EBNF
(*External definitions*)
<translation-unit> ::= <external-declaration> | <translation-unit> <external-declaration>
<external-declaration> ::= <function-definition> | <declaration>
<function-definition> ::= <declaration-specifiers> <declarator> <function-body>
<function-body> ::= <compound-statement>

(*Expressions*)
<primary-expression> ::= <identifier> | <constant> | "(" <expression> ")"

<postfix-expression> ::= <primary-expression> | <postfix-expression> "(" ")" | <postfix-expression> "(" <argument-expression-list> ")" | <postfix-expression> "++" | <postfix-expression> "--"

<argument-expression-list> ::= <assignment-expression> | <argument-expression-list> "," <assignment-expression>

<multiplicative-expression> ::= <postfix-expression> | <multiplicative-expression> "*" <postfix-expression> | <multiplicative-expression> "/" <postfix-expression>

<additive-expression> ::= <multiplicative-expression> | <additive-expression> "+" <multiplicative-expression> | <additive-expression> "-" <multiplicative-expression>

<assignment-expression> ::= <additive-expression> | <postfix-expression> "=" <assignment-expression>

<expression> ::= <assignment-expression>

(*Declarators*)
<declaration> ::= <declaration-specifiers> <init-declarator-list> ";"
<declaration-specifiers> ::= <declaration-specifier> | <declaration-specifier> <declaration-specifiers>
<declaration-specifier> ::= <storage-class-specifier> | <type-specifier-qualifier>
<init-declarator-list> ::= <init-declarator> | <init-declarator-list> "," <init-declarator>
<init-declarator> ::= <declarator> | <declarator> "=" <initializer>
<type-specifier-qualifier> ::= <type-specifier>
<storage-class-specifier> ::= typedef
<type-specifier> ::= void | int | <typedef-name>
<declarator> ::= <direct-declarator>
<direct-declarator> ::= "(" <declarator> ")" | <identifier> | <function-declarator>
<function-declarator> ::= <identifier> "(" ")" | <identifier> "(" <parameter-list> ")"
<parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>
<parameter-declaration> ::= <declaration-specifiers> <identifier>
<typedef-name> ::= <identifier>
<initializer> ::= <assignment-expression>

(*Statements*)
<unlabeled-statement> ::= <expression-statement> | <jump-statement>
<compound-statement> ::= "{" <block-item-list> "}" | "{" "}"
<block-item-list> ::= <block-item> | <block-item-list> <block-item>
<block-item> ::= <declaration> | <unlabeled-statement>
<expression-statement> ::= <expression> ";" | ";"
<jump-statement> ::= "return" ";" | "return" <expression> ";"
```
### 3.2.2 The Parser
#### 3.2.2.1 Why not use a parser generator
There are parser generators that exist such as ANTLR, YACC, BISON etc.. why don't I use them ? Because that's boring :) Am I beginning to have regrets ? Nooo totally not !
#### 3.2.2.2 Implementing AST in Rust
The parse tree will be defined using enums in rust. The advantage of rust enums is that they can store information so we can have the data be stored as another enum or multiple. And given that in each part of the grammar we only choose one branch it is an intuitive option.

##### 3.2.2.2.1 Enum node example
```Rust
// External Definitions
pub enum TranslationUnit {
    ExternalDeclaration(ExternalDeclaration),
}

pub enum ExternalDeclaration {
    FunctionDefinition(FunctionDefinition),
    //Declaration(Declaration),
}

pub enum FunctionDefinition {
    Definition(DeclarationSpecifiers, Declarator, FunctionBody),
}

pub enum FunctionBody {
    CompoundStatement(CompoundStatement),
}

// Expression
pub enum PrimaryExpression {
    Identifier(String),
    Constant(Constants),
    BracketedExpression(Box<Expression>), // PrimaryExpression -> Expression -> ... ->  PrimaryExpression
}

pub enum PostFixExpression {
    PrimaryExpression(PrimaryExpression),
    FunctionCall(Box<PostFixExpression>),
}

pub enum UnaryExpression {
    PostFixExpression(PostFixExpression),
}
```
As can be seen in the grammar rules with multiple branches there is an individual enum option for each, and when the branch has multiple nodes the enum's data is stored in a tuple. `Box<...>` is used in the cases where the enum could create an infinite chain e.g. `PrimaryExpression -> Expression -> ... ->  PrimaryExpression`, when this happens the Rust compiler won't allow it to compile so Box is used so that the the memory will be stored on the heap instead.
##### 3.2.2.2.2 AST Enum leaf nodes
The leaf nodes are based of the lexer grammar rules as defined in[^4]. These may be in future merged with the token categories as these are also enums and this may make the conversion to ast leaf node easier. `DecimalConstant` stores data of type `u128` as this is the largest integer data type in rust as we don't yet know the type of an integer and they won't be negative as the negative sign is stored as an operator.

```Rust
// Lexical Grammar, needed for leaves 
pub enum KeyWords {
    Int,
    Return,
}

pub enum Constants {
    Integer(IntegerConstant), // Future would have floating enumeration etc..
}

pub enum IntegerConstant {
    DecimalConstant(u128),
    // Future has otpionl integer suffix
}
```
#### 3.2.2.3 Typedef Identifier Name issue
The first problem that will come up with a parser is `typedef` as in any type declared with `typedef` will be read by the lexer as an `identifer` rather than a type. A common solution is to have the parser hold a scope table to keep track of identifiers (so a reduced syntax table).

To test any solution I come up for this I will extend the Grammar that I have already defined to include `typedef` and will allow the lexer to lex it as well.

So with the typedef ambiguity we want the parser to be able to parse the following ([[TypeDefAdd.c]]):
```C
typedef int Newint;

int main() {
    Newint add = 1 + 1;
    return add;
}
```

#### 3.2.2.4 Adaptive Look ahead
During discussion in supervisor meeting [[17-11-2026]], we determined that a top down parser would not work exactly like the theory as with in the Programming Languages Principles Design and Implementation module. A common method to implement a Top Down Parser is adaptive look ahead (using ANTLR rather than implementing it).

Adaptive look ahead involves making 'simulations' at decision points where the parser spawns sub parsers to select the best path. Each sub parser goes through the input in lockstep and the sole survivor at a minimum look ahead depth is selected. The parsers also memoize the results to build up a cache for faster runtimes. Semantic predicates are used to choose between ambiguous interpretations e.g. used for type death. The Grammar must not have any left recursion from this as the CFG is used to construct a lookahead DFA instead of comparing the lookahead to a statically computed token set. [^5]

This is a very rough description of ALL and there is much more to it. Ultimately it is very efficient however given that I am implementing this parser by hand implementing this would be it's own masters project.
#### 3.2.2.5 Predictive Recursive Descent
A predictive parser is a parse where the decision is made on the next few tokens e.g. if we are in external definitions and the next tokens cant be used to form a function/variable definition or a type def the parse can throw an error or decide which direction to parse in base on these information. So look ahead is generally 1 or two depending on the rule. There is no backtracking once a decision is made it is done, so the look-ahead is used to know exactly which path to take. We will go with this for the top down parser.
##### 3.2.2.5.1 First error found while doing Predictive Recursive Descent
My initial attempt at Predictive Recursive Descent came with some flaws as I failed to anticipate that when extending the language my implementation would no longer work and would be very cumbersome. The parsing assumes no brackets are used and the type is only one token, so we know that this can break easily with `long long`. Another case where this would break easily would be with cases such as `static const`. Adapting the parser to these cases would be very cumbersome and cause problems. So the solution is something I initially missed and is to rewrite the grammar as e.g. for both cases we are looking for optional storage specifiers and mandatory type specifiers and identifiers. Rewriting the grammar should also reduce the look-ahead.
Initial failed code is below.
```Rust
fn parse_external_declaration(&mut self) -> Option<ExternalDeclaration> {
	use Token::*;
	use Keywords::*;

	// Match to Typespecifier
	if matches!(self.cur_token, Keyword(Typedef)) {
		self.set_lookahead();
	}
   
	// Match to Type
	match self.get_active_token() {
		Identifier(identifier)    => {
			if matches!(self.scope_table.get_symbol_type(identifier.as_str()), Some(SymbolType::Typedef)) {
				self.set_lookahead();
			} else{
				eprintln!("Error on line n, unexpexted symbol {}", identifier);
				process::exit(1);
			}
		},
		Keyword(TypeSpecifier(_)) => self.set_lookahead(),
		_                         => {
			eprintln!("Error on line n, unexpected symbol {:?}", self.get_active_token());
			process::exit(1); 
		},
	}

	// Match to Identifier
	match self.get_active_token() {
		Identifier(identifier) => {
			if matches!(self.scope_table.get_symbol_type(identifier.as_str()), Some(SymbolType::Typedef)) {
				eprintln!("Error on line n, expected Identifier but recieved typedef name");
			}                    
		},
		_ => (),
	};
	// Call the parsing for fucntion definiton or variable depending on results here
}
```

##### 3.2.2.5.2 Grammar Rewrites
For the grammar rewrites the first step is to minimise ambiguities.
Eliminate left recursion - one method to do this instead is to not perform recursion, instead in these cases use iteration, e.g. the example below for translation unit iterates on each new external declaration.
```Rust
/// <translation-unit> ::= <external-declaration> | <translation-unit> <external-declaration>
pub fn parse_translation_unit(&mut self) -> Option<TranslationUnit> {
	if matches!(self.cur_token, Token::Eof) {
		eprintln!("Can't parse an empty file!");
		return None
	}

	let mut cur_translation_unit;
	let mut new_translation_unit;
	let external_declaration = self.parse_external_declaration();
	match external_declaration {
		Some(x) => cur_translation_unit = Some(TranslationUnit::ExternalDeclaration(x)),
		None    => {
			eprintln!("Failed to parse ExternalDefinition");
			return None
		},
	}
	
	while !matches!(self.cur_token, Token::Eof) {
		let external_declaration = self.parse_external_declaration();
		match external_declaration {
			Some(x) => new_translation_unit = Some(TranslationUnit::TranslationUnitList(Box::new(cur_translation_unit.unwrap()), x)),
			None    => {
				eprintln!("Failed to parse Translation Unit");
				return None
			}
		}
		cur_translation_unit = new_translation_unit;
	}
	return cur_translation_unit
}
```

After this we can do left factoring. This is a solution for when the decision between two productions is not clear in predictive recursive descent[^1] e.g. if the look-ahead is large. Left factoring is a grammar transformation where the decision can be deferred.

With the following rules we can see for declaration and function definition when going down the grammar both will start with `<declaration-specifiers> <declarator>` where where the divergence is where the function body begins so `<declaration-specifiers>` and `<declarator>` can be declared first. Note that in the full version of the C grammar `<function-body>` can start with an optional `<attribute-specifier-sequence>` this is also the case for `<declaration>` as well but declaration can also be a `<static_assert-declaration>` or an `<attribute-declaration>`. `<static_assert>` can easily be identified with the Token for `static_assert`, and `<attribute-declaration>` is just an `<attribute-specifier-sequence>` with a semi colon.

```EBNF
<external-declaration> ::= <function-definition> | <declaration>

<function-definition> ::= <declaration-specifiers> <declarator> <function-body>

<declaration> ::= <declaration-specifiers> <init-declarator-list> ";"

<init-declarator-list> ::= <init-declarator> | <init-declarator-list> "," <init-declarator>

<init-declarator> ::= <declarator> | <declarator> = <initializer>
```

With left factoring we can reduce the rules above to the following:
```EBNF
<external-declaration> ::= <declaration-specifiers> <declarator> <external-declaration-prime>

<external-declaration-prime> ::= <function-definition> | <init-declarator-list-prime> ";" | ";"

<function-definition> ::= <function-body>

<init-declarator-list-prime> ::= "=" <initializer> opt(, <init-declarator-list>) | "," <init-declarator-list> 

<init-declarator-list> ::= <init-declarator> | <init-declarator-list> "," <init-declarator>

<init-declarator> ::= <declarator> opt(= <initializer>)
```
Consequences of these changes for the AST, the AST will still follow the structure of the original grammar, and we will still follow one grammar rule per function, though functions such as `parse_function_body` will take extra arguments for rules that were parsed earlier, and extra functions such as `parse_external_declaration_prime` may be used for code to stay "clean".

In the ISO[^4] `<init-declarator-list>` is only ever called by `<declaration>`. 

Another case is below:
```EBNF
<direct-declarator> ::= "(" <declarator> ")" | <identifier> | <function-declarator>

<function-declarator> ::= <direct-declarator> "(" ")" | <direct-declarator> "(" <parameter-type-list> ")"

<parameter-type-list> ::= <parameter-list>

<parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>

<parameter-declaration> ::= <declaration-specifiers> <declaration>
```

However in this case we won't be left factoring the entire section and instead we will be modifying the grammar to match our use case of a subset of C and then left factor. 
```EBNF
<direct-declarator> ::= "(" <declarator> ")" | <identifier> | <function-declarator>

<function-declarator> ::= <identifier> "(" ")" | <identifier> "(" <parameter-list> ")"

<parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>

<parameter-declaration> ::= <declaration-specifiers> <identifier>
```
Furthermore to reduce the length of the AST `<parameter-type-list>` is removed and we go straight to `<parameter-list>`. This is a decision taken as I don't want to spend too long on the parser as it is already taking a long time.

Here `<function-declarator>` also starts with an `<identifier>` so we must parse the `<identifier>` first so with left factoring the grammar above becomes:
```EBNF
<direct-declarator> ::= "(" <declarator> ")" | <identifier> <direct-declarator-prime> 

<direct-declarator-prime> ::= Opt("(" <function-declarator>)

<function-declarator> ::= ")" | <parameter-list> ")"

<parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>

<parameter-declaration> ::= <declaration-specifiers> <identifier>
```
This solution allows us to parse identifier first and check for a left bracket to determine which branch to take.

In this we must also resolve the brackets as we could end up with a very large recursive depth every time a `(` is read when in `<direct-declarator>` so to avoid the case of a large recursive depth when met with `(((((((((... <declarator ...)))))))))` we merge the left brackets together and count their occurrences so that we know how many to consume once done. Th solution is shown below where we count the occurrences of left brackets before the declarator and consume them in one go. Then once `<declarator>` has been parsed we can count the occurrences of closing brackets and if there are too few an error can be raised.
```Rust
fn parse_direct_declarator(&mut self) -> Option<DirectDeclarator> {
	use Punctuators::*;
	
	match &self.cur_token {
		....
		Punctuator(LeftBracket) => {
			let mut bracket_count = 0;
			while matches!(self.cur_token, Punctuator(LeftBracket)) {
				bracket_count += 1;
				self.get_next_token();
			}
			
			if let Some(declarator) = self.parse_declarator().take() {
				while matches!(self.cur_token, Punctuator(RightBracket)) && bracket_count > 0{
					bracket_count -= 1;
					self.get_next_token();
				}
				if bracket_count == 0 {
					return Some(DirectDeclarator::BracketedDeclarator(Box::new(declarator)))
				} else if bracket_count > 0 {
					eprintln!("Error! Expected a )");
				}
			}
		},
		_ => eprintln!("Unexpected Token {:?}", self.cur_token),
	}
	self.parsing_error = true;
	return None
}
```
##### 3.2.2.5.3 Dealing with the typedef ambiguity
We need to add identifiers to the scope table every time a declaration is parsed or when a function definition is parsed.

My solution involves a scope table so that we can check the scope when a new variable/function is declared or type is used to check if the identifier used is in fact a typedef identifier.

To know if the current declaration is a `typedef` when parsing `<declaration-specifiers>` we use a flag to check if `typedef` is used, every time we parse `<declaration-specifiers>` this flag will be reset.

```Rust
fn parse_declaration_specifiers(&mut self) -> Option<DeclarationSpecifiers> {
	use DeclarationSpecifier::*;
	use StorageClassSpecifier::*;
	// reset typedef_flag
	self.typedef_flag = false;
	
	let first_specifier = self.parse_declaration_specifier();
	if matches!(first_specifier, None) {
		return None
	}

	if matches!(first_specifier, Some(StorageClasSpecifier(Typedef))) {
		self.typedef_flag = true;
	}

	let mut cur_specifiers = DeclarationSpecifiers::DeclarationSpecifierSingle(first_specifier.unwrap());
	while let Some(cur_specifier) = self.parse_declaration_specifier().take() {
		if matches!(cur_specifier, StorageClasSpecifier(Typedef)) {
			self.typedef_flag = true;
		}
		cur_specifiers = DeclarationSpecifiers::DeclarationSepcifierList(cur_specifier, Box::new(cur_specifiers));
	}
	return Some(cur_specifiers)
}
```

The following grammar rules are used for creating a new variable/function (so when we add to the scope table):
`<parameter-declaration>`, `<direct-declarator>`, `<function-declarator>`

#### 3.2.2.6 Scope Table
To solve the `typedef` ambiguity I implemented a scope table, I chose to do this rather than the lexer hack as I wanted to keep a layer of separation between the lexer and parser. The scope table acts as a very limited symbol table where we store `identifier` names in a hashmap for each scope. The key is the `identifier` and the `SymbolType` is the value.

`SymbolType` separates `identifers` into 2 categories, `Typedef` and `VariableOrFunc` we don't separate the latter as at this point we don't really care.

```Rust
// Scope table
#[derive(Clone, Copy)]
pub enum SymbolType {
    VariableOrFunc,
    Typedef,
}

struct ScopeTable {
    parent_scope: Option<Box<ScopeTable>>,
    symbols: HashMap<String, SymbolType>,
}

impl ScopeTable {
    pub fn new(parent_scope: Option<Box<ScopeTable>>) -> Self {
        let scope_table = ScopeTable {
            parent_scope,
            symbols: HashMap::new(),
        };
        return scope_table
    }
    
    pub fn add_to_scope(&mut self, identifier: &str, symbol_type: SymbolType) {
        self.symbols.insert(identifier.to_owned(), symbol_type);
    }
```

Each scope points to its `parent_scope` so that it can be recovered when scope is finished. `parent_scope` doesn't point to the child scope as we have no need for the child scope once the scope is over.

```Rust
pub fn new_scope(&mut self) {
	let old_scope = mem::replace(self, ScopeTable::new(None));
	self.parent_scope = Some(Box::new(old_scope));
}

pub fn end_scope(&mut self) {
	if let Some(boxed_scope) = self.parent_scope.take() {
		*self = *boxed_scope;
		return;
	};
	
	eprintln!("Error! Something has gone wrong should not be able to exit scope");
	std::process::exit(1);
}
```

The following functions are helper functions allowing us to easily know information about a symbol.

```Rust
pub fn in_current_scope(&self, identifier: &str) -> bool {
	return self.symbols.contains_key(identifier)
}

pub fn get_symbol_type(&self, identifier: &str) -> Option<SymbolType> {
	if self.in_current_scope(identifier) {
		return Some(self.symbols[identifier])
	}
	match self.parent_scope.as_deref() {
		Some(scope) => return scope.get_symbol_type(identifier),
		None        => return None,
	}
}

pub fn is_typedef_in_cur_scope(&self, identifier: &str) -> bool {
	return self.in_current_scope(identifier) && matches!(self.get_symbol_type(identifier), Some(SymbolType::Typedef))
}

pub fn is_typedef(&self, identifier: &str) -> bool {
	return matches!(self.get_symbol_type(identifier), Some(SymbolType::Typedef))
}
```

#### 3.2.2.7 Pratt Parsing
```EBNF
(*Expressions*)
<primary-expression> ::= <identifier> | <constant> | "(" <expression> ")"

<postfix-expression> ::= <primary-expression> | <postfix-expression> "(" ")" | <postfix-expression> "(" <argument-expression-list> ")"

<argument-expression-list> ::= <assignment-expression> | <argument-expression-list> "," <assignment-expression>

<multiplicative-expression> ::= <postfix-expression> | <multiplicative-expression> "*" <postfix-expression> | <multiplicative-expression> "/" <postfix-expression>

<additive-expression> ::= <multiplicative-expression> | <additive-expression> "+" <multiplicative-expression> | <additive-expression> "-" <multiplicative-expression>

<assignment-expression> ::= <additive-expression> | <postfix-expression> "=" <assignment-expression>

<expression> ::= <assignment-expression>
```
When dealing with operator precedence a common solution is Pratt Parsing. (Interestingly the person who came up with Pratt Parsing, seems to not be a big fan of Automata and BNFs[^6]).


#### 3.2.2.8 Panic Mode
When the parser runs into an error it should keep on going how? Maybe go to next time a semi colon is used or closing curly bracket?
## 3.3 Semantic Analyser

## 3.4 Intermediate Code Generator

## 3.5 Machine-Independent Code Optimiser

## 3.6 Code Generator

## 3.7 Machine-Dependent Code Optimiser
# 4 References
[^1]: Aho, Lam, Sethi, Ullman, 2014, Compilers Principles, Techniques, and Tools Second Edition
[^2]: Andrew W.Appel, 1997, Modern Compiler Implementation in C
[^3]: Brian Kernighan, Dennis Ritchiem, 1998, The C Programming Language (2nd Edition)
[^4]: Jean Heyd Meneide, Freek Wiedijk, Janurary 2024, ISO/IEC 9899:2024 (en) - N3220 working draft
[^5]: Terence Parr, Sam Harwell, Kathleem Fisher, 2014,  Adaptive LL(\*) Parsing: The Power of Dynamic Analysis
[^6]: Vaughan Pratt, 1973, Top Down Operator Precedence
