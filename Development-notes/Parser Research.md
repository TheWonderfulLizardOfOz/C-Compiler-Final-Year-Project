# Notes from[^1]:
- yacc - generates efficient parsers froma a BNF specification
- today parsers are still handwriten
- Grammars that aren't context free have ambiguity (e.g. C)
	- e.g. dangling else, type def
	- Rely on parser for disambiguation
- GLR (Generalised LR) algorithm is a common parsing technique, near linear performance and near deterministeic (look into why a parser wouldn't be deterministic)
- GLL (generalised LL) parsing algorithm newer parsing algorithm using recursive descent
- Rewriting the token stream
- Integrate lexing phase into parser?
- In most langauges longest match is applied

## Typedef ambiguity
The expression `(T) + 1` can have two meanings depenfing on if `T` in the context is a variable or `T` is a type declared using `typedef`. To resolve this, type names should be distinguished from other identifers such as variables and function names during parsing.

However scoping should be taken in account.
```C
typedef int T;
main() {
	int T = 0;
	n = (T) + 1;
}
```
Here`T` is declared as a type alias to `int` and then redeclared as a variable of type `int` in the scope of the `main function`.

# Overall Ideas 
"Lexer hack" or symbol table to disambiguate the language
Splits into parallel paths whenever an ambiguity is hit to discard invalid paths later (GLR)
GLL or GLR
 - shared parse forest
 - GLR would be more usable for bottom up but would be inconvenient for later stages
 
PDA + lexer hack would be less effort
 - lexer checks a symbol table before sending the token
 - Bottom up would require lookahead handling
 
 Using Handwritten recursive descent
- Turn each grammar rule into a function - given the number of grammar rules might be an actual nightmare
- Requires own symbol table instead of shared
- Symbol table and scope tracking global
- walk up chain and first match wins, seems less complicated
- only used for top down

ANTLR?
PEG & Parser Cobinators

# Notes from [^2]
Written by ANTLR developers?
ALL(\*) strategy
- Combines simplicity, efficiency and predictability of top-down LL(k) parsers with power of GLR mechanism for parsing desicions
- O(n^4) in theory but linear in practise
- Launch sub parsers at a decision points
	- So one per alternative production
	- Each sub parser advances through the input in lockstep 
	- Analysis identifies a sole survivor at a minimum look ahead depth that predicts a production
	- If multiple sub parsers coalesce or reach an end of file the predictor announces an ambiguity and resolves in favour of the surviving parser with the lowest production number
		- Productions are numbered to express precedence in order to resolve anmbiguities
			- How does this work if done in lockstep?
			- Semantic predicates (?) can be used to choose between ambiguouse interpretations
				- Used for cases such as typedef
	- ALL(\*) parsers memoize analysis results and build up a cache of DFA that map lookahead phrases to predicted productions
	- Uses graph structured stack (GSS) to avoid redundant computations
- Accepts any CFG that does not contain direct or hidden left recursion
	- adaptive predict analyses the grammar to construct a look ahead DFA instead pf comparing the lookahead to a statically computed token set
		- Takes a nonterminal and parser call stack as parameters and returns the prodicated production number or throws an exception if there is no viable producition

# Pratt Parsing
Argues that a BNF-oriented approach might not be the best option when dealing with precedence (e.g. mathematical expressions)[^3]

# References
[^1]: Afroozeh, Ali, and Anastasia Izmaylova. "One parser to rule them all." _2015 ACM International Symposium on New Ideas, New Paradigms, and Reflections on Programming and Software (Onward!)_. 2015.
[^2]: Terence Parr, Sam Harwell, Kathleem Fisher, 2014,  Adaptive LL(\*) Parsing: The Power of Dynamic Analysis
[^3]: Vaughan Pratt, 1973, Top Down Operator Precedence