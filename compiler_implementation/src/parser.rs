use compiler_implementation::lexer::Token;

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

// External Definitions
pub enum TranslationUnit {
    ExternalDeclaration(ExternalDeclaration),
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

// Declarators
pub enum DeclarationSpecifiers {
    DeclarationSpecifierSingle(DeclarationSepcifier),
    DeclarationSepcifierList(DeclarationSpecifier, Box<DeclarationSpecifiers>),
}

pub enum DeclarationSpecifier {
    TypeSpecifierQualifier(TypeSpecifierQualifier),
}

pub enum TypeSpecifierQualifier {
    TypeSpecifier(TypeSpecifier),
}

pub enum TypeSpecifier {
    Void,
    Int,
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
