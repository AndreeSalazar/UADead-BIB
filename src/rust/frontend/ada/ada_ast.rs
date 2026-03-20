// ============================================================
// Ada AST for UADead-BIB Ada Frontend
// ============================================================
// Ada-specific AST nodes before lowering to shared IR
// Follows the same pattern as c_ast.rs
// ============================================================

/// Ada type representation (before lowering to shared Type)
#[derive(Debug, Clone, PartialEq)]
pub enum AdaType {
    /// Predefined types
    Integer,
    Natural,
    Positive,
    Float,
    Long_Float,
    Boolean,
    Character,
    String,

    /// Sized integer types
    Integer_8,
    Integer_16,
    Integer_32,
    Integer_64,
    Unsigned_8,
    Unsigned_16,
    Unsigned_32,
    Unsigned_64,

    /// Range type: range Low .. High
    Range {
        base: Box<AdaType>,
        low: Box<AdaExpr>,
        high: Box<AdaExpr>,
    },

    /// Modular type: mod N
    Modular(Box<AdaExpr>),

    /// Digits type: digits N (floating point)
    DigitsType {
        digits: Box<AdaExpr>,
        range: Option<(Box<AdaExpr>, Box<AdaExpr>)>,
    },

    /// Delta type: delta D (fixed point)
    DeltaType {
        delta: Box<AdaExpr>,
        range: Option<(Box<AdaExpr>, Box<AdaExpr>)>,
    },

    /// Access type (pointer): access T
    Access(Box<AdaType>),

    /// Array type: array (Index) of Element
    Array {
        index_type: Box<AdaType>,
        element_type: Box<AdaType>,
    },

    /// Unconstrained array: array (Integer range <>) of T
    UnconstrainedArray {
        index_type: Box<AdaType>,
        element_type: Box<AdaType>,
    },

    /// Record type (defined inline)
    Record(Vec<AdaRecordField>),

    /// Tagged record (OOP)
    TaggedRecord {
        parent: Option<Box<AdaType>>,
        fields: Vec<AdaRecordField>,
    },

    /// Named type reference (user-defined)
    Named(std::string::String),

    /// Qualified name: Package.Type
    Qualified {
        package: std::string::String,
        name: std::string::String,
    },

    /// Void equivalent (for procedures)
    Null,
}

/// Record field
#[derive(Debug, Clone, PartialEq)]
pub struct AdaRecordField {
    pub name: std::string::String,
    pub field_type: AdaType,
    pub default_value: Option<AdaExpr>,
}

/// Ada expression
#[derive(Debug, Clone, PartialEq)]
pub enum AdaExpr {
    /// Integer literal
    IntLiteral(i64),

    /// Float literal
    FloatLiteral(FloatWrapper),

    /// String literal
    StringLiteral(std::string::String),

    /// Character literal
    CharLiteral(char),

    /// Boolean literal
    BoolLiteral(bool),

    /// Null literal
    Null,

    /// Identifier (variable/constant name)
    Identifier(std::string::String),

    /// Qualified name: Package.Name
    QualifiedName {
        prefix: std::string::String,
        name: std::string::String,
    },

    /// Binary operation
    BinaryOp {
        op: AdaBinOp,
        left: Box<AdaExpr>,
        right: Box<AdaExpr>,
    },

    /// Unary operation
    UnaryOp {
        op: AdaUnaryOp,
        expr: Box<AdaExpr>,
    },

    /// Comparison
    Comparison {
        op: AdaCmpOp,
        left: Box<AdaExpr>,
        right: Box<AdaExpr>,
    },

    /// Logical operation (and, or, xor, and then, or else)
    LogicalOp {
        op: AdaLogicalOp,
        left: Box<AdaExpr>,
        right: Box<AdaExpr>,
    },

    /// Function/procedure call
    Call {
        name: std::string::String,
        args: Vec<AdaExpr>,
    },

    /// Named parameter call: Func(Param => Value)
    NamedCall {
        name: std::string::String,
        args: Vec<(std::string::String, AdaExpr)>,
    },

    /// Array indexing: A(I)
    Index {
        object: Box<AdaExpr>,
        index: Box<AdaExpr>,
    },

    /// Field access: Rec.Field
    FieldAccess {
        object: Box<AdaExpr>,
        field: std::string::String,
    },

    /// Attribute: Type'Attr (e.g., Integer'First, Array'Length)
    Attribute {
        object: Box<AdaExpr>,
        attribute: std::string::String,
    },

    /// Type conversion: Integer(X)
    TypeConversion {
        target_type: std::string::String,
        expr: Box<AdaExpr>,
    },

    /// Aggregate: (1, 2, 3) or (X => 1, Y => 2)
    Aggregate(Vec<AdaExpr>),

    /// Named aggregate: (Field => Value, ...)
    NamedAggregate(Vec<(std::string::String, AdaExpr)>),

    /// Allocator: new T or new T'(value)
    Allocator {
        alloc_type: std::string::String,
        init_value: Option<Box<AdaExpr>>,
    },

    /// String concatenation: A & B
    Concat {
        left: Box<AdaExpr>,
        right: Box<AdaExpr>,
    },

    /// Membership test: X in Low .. High
    InRange {
        expr: Box<AdaExpr>,
        low: Box<AdaExpr>,
        high: Box<AdaExpr>,
    },

    /// Not in range: X not in Low .. High
    NotInRange {
        expr: Box<AdaExpr>,
        low: Box<AdaExpr>,
        high: Box<AdaExpr>,
    },

    /// Dereference: Ptr.all
    Deref(Box<AdaExpr>),

    /// Exponentiation: X ** N
    Exponent {
        base: Box<AdaExpr>,
        exponent: Box<AdaExpr>,
    },

    /// Abs: abs X
    Abs(Box<AdaExpr>),

    /// Qualified expression: Type'(Expr)
    QualifiedExpr {
        type_name: std::string::String,
        expr: Box<AdaExpr>,
    },
}

/// Wrapper for f64 that implements PartialEq
#[derive(Debug, Clone)]
pub struct FloatWrapper(pub f64);

impl PartialEq for FloatWrapper {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

/// Ada binary operators
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaBinOp {
    Add,    // +
    Sub,    // -
    Mul,    // *
    Div,    // /
    Mod,    // mod
    Rem,    // rem
}

/// Ada unary operators
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaUnaryOp {
    Neg,    // -
    Not,    // not
    Abs,    // abs
}

/// Ada comparison operators
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaCmpOp {
    Eq,     // =
    Ne,     // /=
    Lt,     // <
    Le,     // <=
    Gt,     // >
    Ge,     // >=
}

/// Ada logical operators
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaLogicalOp {
    And,        // and
    Or,         // or
    Xor,        // xor
    AndThen,    // and then (short-circuit)
    OrElse,     // or else (short-circuit)
}

/// Ada parameter mode
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaParamMode {
    In,
    Out,
    InOut,
}

/// Ada parameter declaration
#[derive(Debug, Clone, PartialEq)]
pub struct AdaParam {
    pub name: std::string::String,
    pub mode: AdaParamMode,
    pub param_type: AdaType,
    pub default_value: Option<AdaExpr>,
}

/// Ada statement
#[derive(Debug, Clone, PartialEq)]
pub enum AdaStmt {
    /// Assignment: X := Expr
    Assign {
        target: AdaExpr,
        value: AdaExpr,
    },

    /// If/elsif/else
    If {
        condition: AdaExpr,
        then_body: Vec<AdaStmt>,
        elsif_parts: Vec<(AdaExpr, Vec<AdaStmt>)>,
        else_body: Option<Vec<AdaStmt>>,
    },

    /// Case statement
    Case {
        expr: AdaExpr,
        alternatives: Vec<AdaCaseAlternative>,
    },

    /// While loop: while Cond loop ... end loop
    WhileLoop {
        condition: AdaExpr,
        body: Vec<AdaStmt>,
    },

    /// For loop: for I in Low .. High loop ... end loop
    ForLoop {
        var: std::string::String,
        reverse: bool,
        low: AdaExpr,
        high: AdaExpr,
        body: Vec<AdaStmt>,
    },

    /// Simple (infinite) loop: loop ... end loop
    Loop {
        body: Vec<AdaStmt>,
    },

    /// Exit (break out of loop)
    Exit {
        condition: Option<AdaExpr>,
    },

    /// Return statement
    Return(Option<AdaExpr>),

    /// Procedure call statement
    ProcedureCall {
        name: std::string::String,
        args: Vec<AdaExpr>,
    },

    /// Null statement (no-op)
    NullStmt,

    /// Block: declare ... begin ... end
    Block {
        declarations: Vec<AdaDecl>,
        body: Vec<AdaStmt>,
    },

    /// Raise exception
    Raise {
        exception: std::string::String,
        message: Option<AdaExpr>,
    },

    /// Pragma statement
    Pragma {
        name: std::string::String,
        args: Vec<AdaExpr>,
    },
}

/// Case alternative (when)
#[derive(Debug, Clone, PartialEq)]
pub struct AdaCaseAlternative {
    pub choices: Vec<AdaChoice>,
    pub body: Vec<AdaStmt>,
}

/// Case choice
#[derive(Debug, Clone, PartialEq)]
pub enum AdaChoice {
    Expr(AdaExpr),
    Range(AdaExpr, AdaExpr),
    Others,
}

/// Ada declaration (local or package-level)
#[derive(Debug, Clone, PartialEq)]
pub enum AdaDecl {
    /// Variable declaration: X : Type := Value
    VarDecl {
        name: std::string::String,
        var_type: AdaType,
        is_constant: bool,
        init_value: Option<AdaExpr>,
    },

    /// Type declaration: type T is ...
    TypeDecl {
        name: std::string::String,
        definition: AdaType,
    },

    /// Subtype declaration: subtype S is T range L .. H
    SubtypeDecl {
        name: std::string::String,
        base_type: AdaType,
    },

    /// Number declaration: N : constant := expr
    NumberDecl {
        name: std::string::String,
        value: AdaExpr,
    },

    /// Renaming declaration: X : T renames Y
    RenameDecl {
        name: std::string::String,
        renamed: std::string::String,
    },

    /// Use clause: use Package
    UseClause {
        package: std::string::String,
    },

    /// Subprogram declaration (forward declaration)
    SubprogramDecl {
        name: std::string::String,
        params: Vec<AdaParam>,
        return_type: Option<AdaType>,
    },

    /// Pragma
    PragmaDecl {
        name: std::string::String,
        args: Vec<AdaExpr>,
    },
}

/// Top-level Ada declarations (compilation unit level)
#[derive(Debug, Clone, PartialEq)]
pub enum AdaTopLevel {
    /// with clause: with Package_Name
    WithClause {
        package: std::string::String,
    },

    /// use clause: use Package_Name
    UseClause {
        package: std::string::String,
    },

    /// Procedure definition
    ProcedureDef {
        name: std::string::String,
        params: Vec<AdaParam>,
        declarations: Vec<AdaDecl>,
        body: Vec<AdaStmt>,
        aspects: Vec<AdaAspect>,
    },

    /// Function definition
    FunctionDef {
        name: std::string::String,
        params: Vec<AdaParam>,
        return_type: AdaType,
        declarations: Vec<AdaDecl>,
        body: Vec<AdaStmt>,
        aspects: Vec<AdaAspect>,
    },

    /// Package specification
    PackageSpec {
        name: std::string::String,
        declarations: Vec<AdaDecl>,
        private_decls: Vec<AdaDecl>,
    },

    /// Package body
    PackageBody {
        name: std::string::String,
        declarations: Vec<AdaDecl>,
        body: Option<Vec<AdaStmt>>,
    },

    /// Pragma at compilation unit level
    Pragma {
        name: std::string::String,
        args: Vec<AdaExpr>,
    },
}

/// Ada 2012 aspect specification (Pre, Post, etc.)
#[derive(Debug, Clone, PartialEq)]
pub struct AdaAspect {
    pub name: std::string::String,
    pub value: AdaExpr,
}

/// Ada compilation unit (a .adb or .ads file)
#[derive(Debug, Clone, PartialEq)]
pub struct AdaCompilationUnit {
    pub context_clauses: Vec<AdaTopLevel>,
    pub unit: Vec<AdaTopLevel>,
}

impl AdaCompilationUnit {
    pub fn new() -> Self {
        Self {
            context_clauses: Vec::new(),
            unit: Vec::new(),
        }
    }
}
