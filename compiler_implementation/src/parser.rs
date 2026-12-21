use crate::lexer::*;
use std::collections::HashMap;
use std::mem;
use Token::*;
use Punctuators::*;

// External Definitions
// TranslationUnit is also the entry point
pub enum TranslationUnit {
    ExternalDeclaration(ExternalDeclaration),
    TranslationUnitList(Box<TranslationUnit>, ExternalDeclaration),
}

pub enum ExternalDeclaration {
    FunctionDefinition(FunctionDefinition),
    Declaration(Declaration),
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

pub enum CastExpression {
    UnaryExpression(UnaryExpression),
}

pub enum MultiplicativeExpression {
    CastExpression(CastExpression),
}

pub enum AdditiveExpression {
    MultiplicativeExpression(MultiplicativeExpression),
    Addition(Box<AdditiveExpression>, MultiplicativeExpression),
}

pub enum ShiftExpression {
    AdditiveExpression(AdditiveExpression),
}

pub enum RelationalExpression {
    ShiftExpression(ShiftExpression),
}

pub enum EqualityExpression {
    RelationalExpression(RelationalExpression),
}

pub enum ANDExpression {
    EqualityExpression(EqualityExpression),
}

pub enum ExclusiveORExpression {
    ANDExpression(ANDExpression),
}

pub enum InclusiveORExpression {
    ExclusiveORExpression(ExclusiveORExpression),
}

pub enum LogicalANDExpression {
    InclusiveORExpression(InclusiveORExpression),
}

pub enum LogicalORExpression {
    LogicalANDExpression(LogicalANDExpression),
}

pub enum ConditionalExpression {
    LogicalORExpression(LogicalORExpression),
}

pub enum AssignmentExpression {
    ConditionalExpression(ConditionalExpression),
    Assignment(UnaryExpression, AssignmentOperator, Box<AssignmentExpression>),
}

pub enum AssignmentOperator {
    Equals,
}

pub enum Expression {
    AssignmentExpression(AssignmentExpression),
}

// Declarators
pub enum Declaration {
    Declaration(DeclarationSpecifiers, InitDeclaratorList),
}

pub enum DeclarationSpecifiers {
    DeclarationSpecifierSingle(DeclarationSpecifier),
    DeclarationSepcifierList(DeclarationSpecifier, Box<DeclarationSpecifiers>),
}

pub enum DeclarationSpecifier {
    TypeSpecifierQualifier(TypeSpecifierQualifier),
}

pub enum InitDeclaratorList {
    InitDeclarator(InitDeclarator),
    InitDeclaratorList(Box<InitDeclaratorList>, InitDeclarator) // InitDeclaratorList, InitDeclarator
}

pub enum InitDeclarator {
    Declarator(Declarator),
    DeclaratorAssignment(Declarator, Initializer), // Declarator = Initializer
}

pub enum TypeSpecifierQualifier {
    TypeSpecifier(TypeSpecifier),
}

pub enum StorageClassSpecifier {
    Typedef,
}

pub enum TypeSpecifier {
    Void,
    Int,
    TypedefName(String),
}

pub enum Declarator {
    DirectDeclarator(DirectDeclarator),
}

pub enum DirectDeclarator {
    FunctionDeclarator(Box<FunctionDeclarator>),
    Identifier(String),
}

pub enum FunctionDeclarator {
    DeclaredFunction(DirectDeclarator),
}

pub enum Initializer {
    AssignmentExpression(AssignmentExpression),
}

// Statemets
pub enum UnlabledStatement {
    ExpressionStatement(ExpressionStatement),
    JumpStatement(JumpStatement),
}

pub enum CompoundStatement {
    BlockItemList(BlockItemList),
    EmptyList,
}

pub enum BlockItemList {
    BlockItem(BlockItem),
    BlockItemList(Box<BlockItemList>, BlockItem),
}

pub enum BlockItem {
    BlockItem(UnlabledStatement),
}

pub enum ExpressionStatement {
    Expression(Expression),
    EmptyStatemet,
}

pub enum JumpStatement {
    EmptyReturn,
    ReturnExpression(Expression),
}

// Scope table
#[derive(Clone, Copy)]
pub enum SymbolType {
    VariableOrFunc,
    Typedef,
}

struct ScopeTable {
    parent_scope: Option<Box<&mut ScopeTable>>,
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

    pub fn new_scope(&mut self) {
        let old_scope = mem::replace(self, ScopeTable::new(None));
        self.parent_scope = Some(Box::new(old_scope));
    }

    pub fn end_scope(&mut self) {
        if matches!(self.parent_scope, Some(_)) {
            *self = *self.parent_scope.unwrap();
            return;
        }
        
        eprintln!("Error! Something has gone wrong should not be able to exit scope");
        std::process::exit(1);
    }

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
}
 
// Needs lifetime because Lexer needs a lifetime
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    cur_token: Token,
    // Every time we add to the 
    scope_table: ScopeTable,
    lookahead: Vec<Token>, 
    lookahead_value: i8,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let cur_token = lexer.get_next_token();
        let parser = Parser {
            lexer,
            cur_token,
            scope_table: ScopeTable::new(None),
            lookahead: Vec::new(),
            lookahead_value: -1,
        };
        return parser
    }

    // Purely exists for sanity checking testing
    pub fn print_cur_token(&mut self) {
        println!("{:?}", self.cur_token);
    }

    // Inspired by llvm kaleidoscope tutorial just makes setting the nexr token easier :)
    fn get_next_token(&mut self) {
        if self.lookahead.is_empty() {
            self.cur_token = self.lexer.get_next_token();
        } else {
            self.cur_token = self.lookahead.remove(0);
            self.lookahead_value -= 1;
        }
    }

    fn set_lookahead(&mut self) {
        let next_token = self.lexer.get_next_token();
        self.lookahead.push(next_token);
        self.lookahead_value += 1;
    }

    fn get_lookahead(&self, index: i8) -> &Token {
        return &self.lookahead[index as usize]
    }

    fn get_active_token(&self) -> &Token {
        if self.lookahead_value < -1 {
            return &self.cur_token;
        } else {
            return self.get_lookahead(self.lookahead_value)
        }
    }

    fn parse_jump_statement(&mut self) -> Option<JumpStatement> {
        return None
    }

    fn parse_expression_statement(&mut self) -> Option<ExpressionStatement> {
        return None
    }

    /// <block-item> ::= <declaration> | <unlabled-statement>
    fn parse_block_item(&mut self) -> Option<BlockItem> {
        return None
    }

    /// <block-item-list> ::= <block-item> | <block-item-list> <block-item>
    fn parse_block_item_list(&mut self) -> Option<BlockItemList> {
        let mut block_item;
        let mut block_item_list;

        block_item = self.parse_block_item();
        if matches!(block_item, None) {
            return None
        }

        block_item_list = BlockItemList::BlockItem(block_item.unwrap());
        // block-item-list is only ever called by compound statement, but if this returns none need to figure out how to mention expected
        // There is the question of how can it tell if the error is from a missing right curly brace ? Maybe insert the token on error in block item ?
        while !matches!(self.cur_token, Punctuator(RightCurlyBrace)) {
            block_item = self.parse_block_item();
            match block_item {
                Some(x) => block_item_list = BlockItemList::BlockItemList(Box::new(block_item_list), x),
                None    => return None,
            }
        }
        return Some(block_item_list)
    }

    /// <compound-statement> ::= "{" <block-item-list> "}" | "{" "}"
    fn parse_compound_statement(&mut self) -> Option<CompoundStatement> {
        if !matches!(self.cur_token, Punctuator(LeftCurlyBrace)) {
            eprintln!("Error: expected {{");
            return None
        }
        self.get_next_token();

        // Parse <compound-statement> ::= "{" "}"
        if matches!(self.cur_token, Punctuator(RightCurlyBrace)) {
            return Some(CompoundStatement::EmptyList)
        }

        // Parse <compound-statement> ::= "{" <block-item-list> "}"
        self.scope_table.new_scope();
        let block_item_list = self.parse_block_item_list();
        if matches!(block_item_list, None) {
            self.scope_table.end_scope();
            return None
        }
        if matches!(self.cur_token, Punctuator(LeftCurlyBrace)) {
            return Some(CompoundStatement::BlockItemList(block_item_list.unwrap()))
        }
        eprintln!("Error expected }}");
        return None
    }

    fn parse_unlabled_statemen(&mut self) -> Option<UnlabledStatement> {
        return None
    }

    fn parse_initialzer(&mut self) -> Option<Initializer> {
        return None
    }
    
    fn parse_function_declarator(&mut self) -> Option<FunctionDeclarator> {
        return None
    }

    fn parse_declarator(&mut self) -> Option<Declarator> {
        return None
    }

    fn parse_type_specifier(&mut self) -> Option<TypeSpecifier> {
        return None
    }

    fn parse_storage_class_specifier(&mut self) -> Option<StorageClassSpecifier> {
        return None
    }
    
    fn parse_type_specifier_qualifier(&mut self) -> Option<TypeSpecifierQualifier> {
        return None
    }

    fn parse_init_declarator(&mut self) -> Option<InitDeclarator> {
        return None
    }

    fn parse_init_declarator_list(&mut self) -> Option<InitDeclaratorList> {
        return None
    }

    fn parse_declaration_specifier(&mut self) -> Option<DeclarationSpecifier> {
        return None
    }

    fn parse_declaration_specifiers(&mut self) -> Option<DeclarationSpecifiers> {
        return None
    }

    fn parse_declaration(&mut self) -> Option<Declaration> {
        return None
    }

    fn parse_expression(&mut self) -> Option<Expression> {
        return None
    }

    fn parse_assignment_operator(&mut self) -> Option<AssignmentOperator> {
        return None
    }

    fn parse_assignment_expression(&mut self) -> Option<AssignmentExpression> {
        return None
    }

    fn parse_conditional_expression(&mut self) -> Option<ConditionalExpression> {
        return None
    }

    fn parse_logical_OR_expression(&mut self) -> Option<LogicalORExpression> {
        return None
    }

    fn parse_logical_AND_expression(&mut self) -> Option<LogicalANDExpression> {
        return None
    }

    fn parse_inclusive_OR_expression(&mut self) -> Option<InclusiveORExpression> {
        return None
    }

    fn parse_exclusive_OR_expression(&mut self) -> Option<ExclusiveORExpression> {
        return None
    }

    fn parse_AND_expression(&mut self) -> Option<ANDExpression> {
        return None
    }

    fn parse_equality_expression(&mut self) -> Option<EqualityExpression> {
        return None
    }

    fn parse_relational_expression(&mut self) -> Option<RelationalExpression> {
        return None
    }

    fn parse_shift_expression(&mut self) -> Option<ShiftExpression> {
        return None
    }

    fn parse_additive_expression(&mut self) -> Option<AdditiveExpression> {
        return None
    }

    fn parse_multiplicative_expression(&mut self) -> Option<MultiplicativeExpression> {
        return None
    }

    fn parse_cast_expression(&mut self) -> Option<CastExpression> {
        return None
    }

    fn parse_unary_expression(&mut self) -> Option<UnaryExpression> {
        return None
    }

    fn parse_post_fix_expression(&mut self) -> Option<PostFixExpression> {
        return None
    }

    fn parse_primary_expression(&mut self) -> Option<PrimaryExpression> {
        return None
    }

    /// <function-body> ::= <compound-statement>
    fn parse_function_body(&mut self) -> Option<FunctionBody> {
        let compound_statement = self.parse_compound_statement();
        match compound_statement {
            Some(x) => return Some(FunctionBody::CompoundStatement(x)),
            None    => return None,
        };
    }    

    /// <function-definition> ::= <declaration-specifiers> <declarator> <function-body>
    // Left factord: <function-definition
    fn parse_function_definition(&mut self, declaration_specifiers: DeclarationSpecifiers, declarator: Declarator) -> Option<FunctionDefinition> {
        let function_body = self.parse_function_body();
        match function_body {
            Some(x) => return Some(FunctionDefinition::Definition(declaration_specifiers, declarator, x)),
            None    => return None,
        };
    }

    /// <init-declarator-list-prime> ::= = <initializer> opt(, <init-declarator-list>) | "," <init-declarator-list> 
    // Uses functionality of init-declarator-list
    // Note that I still need to sort out typedef stuff here
    fn parse_init_declarator_list_prime(&mut self, declarator: Declarator) -> Option<InitDeclaratorList> {
        let mut cur_init_declarator;
        let mut cur_init_declarator_list;
        
        if matches!(self.cur_token, Punctuator(Equals)) {
            self.get_next_token();
            let initialiser = self.parse_initialzer();
            if matches!(initialiser, None) {
                eprintln!("Expected an Initializer");
                return None
            }
            cur_init_declarator = Some(InitDeclarator::DeclaratorAssignment(declarator, initialiser.unwrap()));
        } else {
            cur_init_declarator = Some(InitDeclarator::Declarator(declarator));
        }

        cur_init_declarator_list = InitDeclaratorList::InitDeclarator(cur_init_declarator.unwrap());
        while matches!(self.cur_token, Punctuator(Comma)) {
            self.get_next_token();
            cur_init_declarator = self.parse_init_declarator();

            if matches!(cur_init_declarator, None) {
                eprintln!("Failes to match InitDeclarator");
                return None
            }
            cur_init_declarator_list = InitDeclaratorList::InitDeclaratorList(Box::new(cur_init_declarator_list), cur_init_declarator.unwrap());
        }
        
        return Some(cur_init_declarator_list)
    }
    
    /// <external-declaration> ::= <function-definition> | <declaration>
    // Left factored:
    // <external-declaration> ::= <declaration-specifiers> <declarator> external-declaration-prime>
    fn parse_external_declaration(&mut self) -> Option<ExternalDeclaration> {
        let declaration_specifiers = self.parse_declaration_specifiers();
        if matches!(declaration_specifiers, None) {
            eprintln!("Failed to parse DeclarationSpecifiers");
            return None
        }

        let declarator = self.parse_declarator();
        if matches!(declarator, None) {
            eprintln!("Failed to parse Declarator");
        }

        // <external-declaration-prime> ::= <function-definition> | <declaration> ";" | ";"
        // <function-definition> ::= <function-body> ::= <compound-statement>, compound statement alwars starts with "{"
        // Need to keep track of function name in typedef
        if matches!(self.cur_token, Punctuator(LeftCurlyBrace)) {
            // Don't consume {
            let function_definition = self.parse_function_definition(declaration_specifiers.unwrap(), declarator.unwrap());
            match function_definition {
                Some(x) => return Some(ExternalDeclaration::FunctionDefinition(x)),
                None    => {
                    eprintln!("Failed to parse Function Definition");
                    return  None  
                },
            }
        } // ";" case so external-declaration -> declaration -> declaration-specifiers (init-declaratoror-list -> init-declarator -> declarator) ";"
        else if matches!(self.cur_token, Punctuator(SemiColon)) {
            self.get_next_token();
            let init_declarator_list = InitDeclaratorList::InitDeclarator(InitDeclarator::Declarator(declarator.unwrap()));
            let declaration = Declaration::Declaration(declaration_specifiers.unwrap(), init_declarator_list);
            // Sort out type def stuff
            return Some(ExternalDeclaration::Declaration(declaration))
        } // init-declarator-list-prime ";" case so external-declaration -> declaration -> declaration-sepcifiers (init-declarator-list -> declarator opt(= inisialiser) opt(init-declarator-list)) ; 
        else {
            let init_declarator_list = self.parse_init_declarator_list_prime(declarator.unwrap());
            if matches!(init_declarator_list, None) {
                eprintln!("Error matching Init Declarator List Prime");
                return None
            }
            let declaration = Declaration::Declaration(declaration_specifiers.unwrap(), init_declarator_list.unwrap());
            if matches!(self.cur_token, Punctuator(SemiColon)) {
                self.get_next_token();
                return Some(ExternalDeclaration::Declaration(declaration))
            } else {
                eprintln!("Expected ;");
            }
        }
        
        return None
    }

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
}
