use crate::lexer::*;
use std::collections::HashMap;
use std::mem;
use std::str::Matches;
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
    StorageClasSpecifier(StorageClassSpecifier)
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
    Identifier(String),
    BracketedDeclarator(Box<Declarator>),
    FunctionDeclarator(FunctionDeclarator),
}

pub enum FunctionDeclarator {
    ParameterlessFunction(String),
    ParameteredFunction(String, ParameterList),
}

pub enum ParameterList {
    ParameterDeclaration(ParameterDeclaration),
    ParameterList(Box<ParameterList>, ParameterDeclaration),
}

pub enum ParameterDeclaration {
    ParameterDeclaration(DeclarationSpecifiers, String),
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
    UnlabeledStatement(UnlabledStatement),
    Declaration(Declaration),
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
}
 
// Needs lifetime because Lexer needs a lifetime
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    cur_token: Token,
    // Every time we add to the 
    scope_table: ScopeTable,
    lookahead: Vec<Token>, 
    lookahead_value: i8,
    parsing_error: bool,
    typedef_flag: bool,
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
            parsing_error: false,
            typedef_flag: false,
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

    /// <jump-statement> ::= "return" ";" | "return" <expression> ";"
    // Already know that current token is return
    fn parse_jump_statement(&mut self) -> Option<JumpStatement> {
        // Consume "return"
        self.get_next_token();
        match self.cur_token {
            Punctuator(SemiColon) => {
                self.get_next_token();
                return Some(JumpStatement::EmptyReturn)
            },
            _ => {
                if let Some(expression) = self.parse_expression().take() {
                    if matches!(self.cur_token, Punctuator(SemiColon)) {
                        self.get_next_token();
                        return Some(JumpStatement::ReturnExpression(expression))
                    } else {
                        eprintln!("Error! Expected ;");
                        self.parsing_error = true;
                    }
                }
            }
        }
        return None
    }

    /// <expression-statement> ::= <expression> ";" | ";"
    fn parse_expression_statement(&mut self) -> Option<ExpressionStatement> {
        return None
    }

    /// <block-item> ::= <declaration> | <unlabled-statement>
    // If starts wuth a declaratirion specifier so storage-classspecifier type-specififer or function specifier (not currently implemented)
    // Here we must check if an identifier is actually a type
    fn parse_block_item(&mut self) -> Option<BlockItem> {
        match &self.cur_token {
            Keyword(Keywords::StorageClassSpecifier(_)) | Keyword(Keywords::TypeSpecifier(_)) => {
                if let Some(declaration) = self.parse_declaration().take() {
                    return Some(BlockItem::Declaration(declaration))
                }
                return None
            },
            Identifier(x) => {
                // The identifier might actually be a type
                if self.scope_table.is_typedef(x) {
                    if let Some(declaration) = self.parse_declaration().take() {
                        return Some(BlockItem::Declaration(declaration))
                    }
                    return None
                } 
                if let Some(unlabeled_statement) = self.parse_unlabeled_statemen().take() {
                    return Some(BlockItem::UnlabeledStatement(unlabeled_statement))
                }
                return None
            },
            _ => {
                if let Some(unlabled_statement) = self.parse_unlabeled_statemen().take() {
                    return Some(BlockItem::UnlabeledStatement(unlabled_statement))
                }
                return None 
            },
        }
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
            self.parsing_error = true;
            return None
        }
        self.get_next_token();

        // Parse <compound-statement> ::= "{" "}"
        if matches!(self.cur_token, Punctuator(RightCurlyBrace)) {
            self.get_next_token();
            return Some(CompoundStatement::EmptyList)
        }

        // Parse <compound-statement> ::= "{" <block-item-list> "}"
        self.scope_table.new_scope();
        let block_item_list = self.parse_block_item_list();
        self.scope_table.end_scope();
        if matches!(block_item_list, None) {
            return None
        }
        if matches!(self.cur_token, Punctuator(RightCurlyBrace)) {
            self.get_next_token();
            return Some(CompoundStatement::BlockItemList(block_item_list.unwrap()))
        }
        eprintln!("Error expected }}");
        self.parsing_error = true;
        return None
    }

    /// <unlabeled-statement> ::= <expression-statement> | <jump-statement>
    fn parse_unlabeled_statemen(&mut self) -> Option<UnlabledStatement> {
        if matches!(self.cur_token, Keyword(Keywords::Return)) {
            if let Some(jump_statement) = self.parse_jump_statement().take() {
                return Some(UnlabledStatement::JumpStatement(jump_statement))
            }
        } else {
            if let Some(expression_statement) = self.parse_expression_statement() {
                return Some(UnlabledStatement::ExpressionStatement(expression_statement))
            }
        }
        return None
    }

    /// <initializer> ::= <assignment-expression>
    fn parse_initialzer(&mut self) -> Option<Initializer> {
        if let Some(assignment_expression) = self.parse_assignment_expression().take() {
            return Some(Initializer::AssignmentExpression(assignment_expression))
        }
        return None
    }

    /// <parameter-declaration> ::= <declaration-specifiers> <identifier>
    fn parse_parameter_declaration(&mut self) -> Option<ParameterDeclaration> {
        let declaration_specifiers = self.parse_declaration_specifiers();
        if matches!(declaration_specifiers, None) {
            return None
        }

        match &self.cur_token {
            Identifier(x) => {
                if self.scope_table.is_typedef_in_cur_scope(x) {
                    eprintln!("Error! {} is a type not an Identifier in current scope", x);
                    self.parsing_error = true;
                    return None    
                }
                let parameter_declaration = Some(ParameterDeclaration::ParameterDeclaration(declaration_specifiers.unwrap(), x.to_owned()));
                if self.typedef_flag {
                    self.scope_table.add_to_scope(x, SymbolType::Typedef);
                } else {
                    self.scope_table.add_to_scope(x, SymbolType::VariableOrFunc);
                }
                self.get_next_token();
                return parameter_declaration
            },
            _ => {
                eprintln!("Unexpected token {:?}", self.cur_token);
                self.parsing_error = true;
            }
        }
        return None
    } 

    /// <parameter-list> ::= <parameter-declaration> | <parameter-list> "," <parameter-declaration>
    fn parse_parameter_list(&mut self) -> Option<ParameterList> {
        let first_item = self.parse_parameter_declaration();
        if matches!(first_item, None) {
            return None
        }

        let mut cur_list = ParameterList::ParameterDeclaration(first_item.unwrap());
        // Loop while a comma is found as the previous will tokens will be consumed every time
        while matches!(self.cur_token, Punctuator(Comma)) {
            self.get_next_token();
            if let Some(parameter_declaration) = self.parse_parameter_declaration().take() {
                cur_list = ParameterList::ParameterList(Box::new(cur_list), parameter_declaration);
            } else  {
                return None
            }
        }
        return Some(cur_list)
    }

    /// <function-declarator> ::= <identifier> "(" ")" | <identifier> "(" <parameter-list> ")"
    // We already have the identifier and know that the current token is a "("
    fn parse_function_declarator(&mut self, identifier: String) -> Option<FunctionDeclarator> {
        // Consume the left bracket
        self.get_next_token();
        if matches!(self.cur_token, Punctuator(RightBracket)) {
            self.get_next_token();
            return Some(FunctionDeclarator::ParameterlessFunction(identifier))
        } 

        if let Some(parameter_list) = self.parse_parameter_list().take() {
            if matches!(self.cur_token, Punctuator(RightBracket)) {
                self.get_next_token();
                return Some(FunctionDeclarator::ParameteredFunction(identifier, parameter_list))
            }
        }

        println!("Error! expeected a ) but there was none");
        return None
    }
    
    /// <direct-declarator> ::= "(" <declarator> ")" | <identifier> | <function-declarator>
    fn parse_direct_declarator(&mut self) -> Option<DirectDeclarator> {
        use Punctuators::*;
        
        match &self.cur_token {
            Identifier(x) => {
                // Check if identifier is actually  a type
                if self.scope_table.is_typedef_in_cur_scope(x) {
                    eprintln!("Error! {} is declared as a type in current scope", x);
                    self.parsing_error = true;
                    return None
                } 
                // otherwise add identifier to scope table (double declarations will be caught in next phase)
                else if self.typedef_flag {
                    self.scope_table.add_to_scope(x, SymbolType::Typedef);
                }
                else {
                    self.scope_table.add_to_scope(x, SymbolType::VariableOrFunc);
                }
                
                let identifier = x.to_owned();
                self.get_next_token();
                if !matches!(self.cur_token, Punctuator(LeftBracket)) {
                    return Some(DirectDeclarator::Identifier(identifier))
                }
                if let Some(function_declarator) = self.parse_function_declarator(identifier) {
                    return Some(DirectDeclarator::FunctionDeclarator(function_declarator))
                } 
            },
            Punctuator(LeftBracket) => {
                // Avoid uneccessary recursion on the case of ((((( <declarator>  )))))
                let mut bracket_count = 0;
                while matches!(self.cur_token, Punctuator(LeftBracket)) {
                    bracket_count += 1;
                    self.get_next_token();
                }
                
                if let Some(declarator) = self.parse_declarator().take() {
                    // Only count up until 0 as the next bracket could be for another part of the grammar
                    // At this stage shouldn't be possible but nice to keep to avoid headaches in the future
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
    
    /// <declarator> ::= <direct-declarator>
    fn parse_declarator(&mut self) -> Option<Declarator> {
        if let Some(direct_declarator) = self.parse_direct_declarator().take() {
            return Some(Declarator::DirectDeclarator(direct_declarator))
        }
        return None
    }

    /// <type-specifier> ::= void | int | <type-defname>
    // At this point we already know that the current token if it is an identifier is a typedef name just need to make sure it is in scope
    fn parse_type_specifier(&mut self) -> Option<TypeSpecifier> {
        // Next token is called in callee so no need to consume (Token should be consumed in this function but it is cleaner later)
        // The difference between the lexer and parser typespecifier being a matter of plurality is an issue
        match &self.cur_token {
            Keyword(Keywords::TypeSpecifier(TypeSpecifiers::Void)) => return Some(TypeSpecifier::Void),
            Keyword(Keywords::TypeSpecifier(TypeSpecifiers::Int))  => return Some(TypeSpecifier::Int),
            Identifier(x) => {
                if self.scope_table.is_typedef(x) {
                    return Some(TypeSpecifier::TypedefName(x.to_owned()));
                } 
                eprintln!("Error! Expected a type but received an identifier {}", x);
                self.parsing_error = true;
                return None
            }        
            _ => return None,
        }
    }

    /// <storage-class-specifier> ::= typedef
    fn parse_storage_class_specifier(&mut self) -> Option<StorageClassSpecifier> {
        match self.cur_token {
            Keyword(Keywords::StorageClassSpecifier(StorageClassSpecifiers::Typedef)) => {
                // Consume token
                self.get_next_token();
                return Some(StorageClassSpecifier::Typedef)
            },
            _ => {
                eprintln!("Error! Unexpected token {:?}", self.cur_token);
                self.parsing_error = true;
                return None
            }
        }
    }

    /// <type-sepcifier-qualifier> ::= <type-specifier>
    fn parse_type_specifier_qualifier(&mut self) -> Option<TypeSpecifierQualifier> {
        let type_specifier = self.parse_type_specifier();

        if matches!(type_specifier, None) {
            // With predicitve parsing we shouldn't be here but error message in case
            eprintln!("Error! Unexpected Token {:?}", self.cur_token);
            self.parsing_error = true;
            return None
        }
        // Consume type
        self.get_next_token();
        return Some(TypeSpecifierQualifier::TypeSpecifier(type_specifier.unwrap()))
    }

    /// <init-declarator> ::= <declarator> | <declarator> = <initializer>
    fn parse_init_declarator(&mut self) -> Option<InitDeclarator> {
        if let Some(declarator) = self.parse_declarator().take() {
            match self.cur_token {
                Punctuator(Equals) => {
                    // Consume token
                    self.get_next_token();
                    if let Some(initialiser) = self.parse_initialzer() {
                        return Some(InitDeclarator::DeclaratorAssignment(declarator, initialiser))
                    }
                },
                _ => return Some(InitDeclarator::Declarator(declarator)),
            }
        }
        return None
    }

    /// <init-declarator-list> ::= <init-declarator> | <init-declarator-list> "," <init-declarator>
    fn parse_init_declarator_list(&mut self) -> Option<InitDeclaratorList> {
        let first_declarator = self.parse_init_declarator();

        if matches!(first_declarator, None) {
            return None
        }

        let mut cur_list = InitDeclaratorList::InitDeclarator(first_declarator.unwrap());
        while matches!(self.cur_token, Punctuator(Comma)) {
            // consume comma
            self.get_next_token();
            if let Some(init_declarator) = self.parse_init_declarator().take() {
                cur_list = InitDeclaratorList::InitDeclaratorList(Box::new(cur_list), init_declarator);
            } else {
                return None
            }
        }
        return Some(cur_list)
    }

    /// <declaration-specifier> ::= <storage-class-specifier> | <type-specifier-qualifier>
    fn parse_declaration_specifier(&mut self, first_pass: bool) -> Option<DeclarationSpecifier> {
        match self.cur_token {
            Identifier(_) | Keyword(Keywords::TypeSpecifier(_)) => {
                if let Some(type_specifier) = self.parse_type_specifier_qualifier().take() {
                    return Some(DeclarationSpecifier::TypeSpecifierQualifier(type_specifier))
                }
            },
            Keyword(Keywords::StorageClassSpecifier(_))        => {
                if let Some(storage_specifier) = self.parse_storage_class_specifier().take() {
                    return Some(DeclarationSpecifier::StorageClasSpecifier(storage_specifier))
                }
            },
            _ => {
                if first_pass {
                    eprintln!("Error unexpected token {:?}", self.cur_token);
                    self.parsing_error = true;
                }
            }
        }
        
        return None
    }

    /// <declaration-specifiers> ::= <declaration-specifier> | <declaration-specifier> <declaration-specifiers>
    // Important to note that this is the only case there the list is on the left rather than the right
    fn parse_declaration_specifiers(&mut self) -> Option<DeclarationSpecifiers> {
        use DeclarationSpecifier::*;
        use StorageClassSpecifier::*;
        // reset typedef_flag
        self.typedef_flag = false;
        
        let first_specifier = self.parse_declaration_specifier(true);
        if matches!(first_specifier, None) {
            return None
        }

        if matches!(first_specifier, Some(StorageClasSpecifier(Typedef))) {
            self.typedef_flag = true;
        }

        let mut cur_specifiers = DeclarationSpecifiers::DeclarationSpecifierSingle(first_specifier.unwrap());
        while let Some(cur_specifier) = self.parse_declaration_specifier(false).take() {
            if matches!(cur_specifier, StorageClasSpecifier(Typedef)) {
                self.typedef_flag = true;
            }
            cur_specifiers = DeclarationSpecifiers::DeclarationSepcifierList(cur_specifier, Box::new(cur_specifiers));
        }
        return Some(cur_specifiers)
    }

    /// <declaration> ::= <declaration-specifiers> <init-declarator-list> ;
    fn parse_declaration(&mut self) -> Option<Declaration> {
        let declaration_specifiers = self.parse_declaration_specifiers();
        if matches!(declaration_specifiers, None) {
            return None
        }

        let init_declarator_list = self.parse_init_declarator_list();
        if matches!(init_declarator_list, None) {
            return None
        }

        if !matches!(self.cur_token, Punctuator(SemiColon)) {
            eprintln!("Error! Expected ;");
            self.parsing_error = true;
            return None
        }

        self.get_next_token();
        return Some(Declaration::Declaration(declaration_specifiers.unwrap(), init_declarator_list.unwrap()))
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
        // Enter function outer scope (parameters are in the outer scope)
        self.scope_table.new_scope();
        let compound_statement = self.parse_compound_statement();
        // End function outer scope
        self.scope_table.end_scope();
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
            return None
        }

        let declarator = self.parse_declarator();
        if matches!(declarator, None) {
            return None
        }

        // <external-declaration-prime> ::= <function-definition> | <declaration> ";" | ";"
        // <function-definition> ::= <function-body> ::= <compound-statement>, compound statement alwars starts with "{"
        // Need to keep track of function name in typedef
        if matches!(self.cur_token, Punctuator(LeftCurlyBrace)) {
            // Don't consume {
            let function_definition = self.parse_function_definition(declaration_specifiers.unwrap(), declarator.unwrap());
            match function_definition {
                Some(x) => return Some(ExternalDeclaration::FunctionDefinition(x)),
                None    => return  None,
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
                return None
            }
            let declaration = Declaration::Declaration(declaration_specifiers.unwrap(), init_declarator_list.unwrap());
            if matches!(self.cur_token, Punctuator(SemiColon)) {
                self.get_next_token();
                return Some(ExternalDeclaration::Declaration(declaration))
            } else {
                eprintln!("Expected ;");
                self.parsing_error = true;
            }
        }
        
        return None
    }

    /// <translation-unit> ::= <external-declaration> | <translation-unit> <external-declaration>
    pub fn parse_translation_unit(&mut self) -> Option<TranslationUnit> {
        if matches!(self.cur_token, Token::Eof) {
            eprintln!("Can't parse an empty file!");
            self.parsing_error = true;
            return None
        }

        let mut cur_translation_unit;
        let mut new_translation_unit;
        let external_declaration = self.parse_external_declaration();
        match external_declaration {
            Some(x) => cur_translation_unit = Some(TranslationUnit::ExternalDeclaration(x)),
            None    => return None,
        }
        
        while !matches!(self.cur_token, Token::Eof) {
            let external_declaration = self.parse_external_declaration();
            match external_declaration {
                Some(x) => new_translation_unit = Some(TranslationUnit::TranslationUnitList(Box::new(cur_translation_unit.unwrap()), x)),
                None    => return None,
            }
            cur_translation_unit = new_translation_unit;
        }
        return cur_translation_unit
    }
}
