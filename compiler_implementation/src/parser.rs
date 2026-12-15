use crate::lexer::*;

// External Definitions
// TranslationUnit is also the entry point
pub enum TranslationUnit {
    ExternalDeclaration(ExternalDeclaration),
    TranslationUnit(Box<TranslationUnit>, ExternalDeclaration),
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
    // InitDeclaratorList(Box<InitDeclaratorList>, InitDeclarator) // InitDeclaratorList, InitDeclarator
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

// Needs lifetime because Lexer needs a lifetime
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    cur_token: Token,
    type_vec_stack: Vec<Vec<String>>,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let cur_token = lexer.get_next_token();
        let parser = Parser {
            lexer,
            cur_token,
            type_vec_stack: Vec::new(),
        };
        return parser
    }

    // Purely exists for sanity checking testing
    pub fn print_cur_token(&mut self) {
        println!("{:?}", self.cur_token);
    }

    // Inspired by llvm kaleidoscope tutorial just makes setting the nexr token easier :)
    fn get_next_token(&mut self) {
        self.cur_token = self.lexer.get_next_token();   
    }

    fn parse_jump_statement(&mut self) -> Option<JumpStatement> {
        return None
    }

    fn parse_expression_statement(&mut self) -> Option<ExpressionStatement> {
        return None
    }

    fn parse_block_item(&mut self) -> Option<BlockItem> {
        return None
    }

    fn parse_block_item_list(&mut self) -> Option<BlockItemList> {
        return None
    }

    fn parse_compound_statement(&mut self) -> Option<CompoundStatement> {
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

    fn parse_function_body(&mut self) -> Option<FunctionBody> {
        return None
    }    

    // <function-definition> ::= <declaration-specifiers> <declarator> <function-body>
    fn parse_function_definition(&mut self) -> Option<FunctionDefinition> {
        return None
    }
    
    // <external-declaration> ::= <function-definition> 
    fn parse_external_declaration(&mut self) -> Option<ExternalDeclaration> {
        let function_definition = self.parse_function_definition();
        match function_definition {
            Some(x) => {
                println!("Parsed ExternalDeclaration -> FunctionDefinition");
                return Some(ExternalDeclaration::FunctionDefinition(x));
            },
            _       => println!("No match"),
        }
        return None
    }

    /// <translation-unit> ::= <external-declaration>
    pub fn parse_translation_unit(&mut self) -> Option<TranslationUnit> {
        let external_declaration = self.parse_external_declaration();
        match external_declaration {
            Some(x) => {
                println!("Parsed TranslationUnit -> ExternalDeclaration");
                return Some(TranslationUnit::ExternalDeclaration(x))
            },
            None    => eprintln!("Error! Could not parse from start")
        }
        return None
    }
}
