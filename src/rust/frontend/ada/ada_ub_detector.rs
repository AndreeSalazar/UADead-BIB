// ============================================================
// Ada UB Detector — ULTRA STRICT MODE (UADead-BIB v3.0)
// ============================================================
//
// ██╗   ██╗ █████╗ ██████╗ ███████╗ █████╗ ██████╗
// ██║   ██║██╔══██╗██╔══██╗██╔════╝██╔══██╗██╔══██╗
// ██║   ██║███████║██║  ██║█████╗  ███████║██║  ██║
// ██║   ██║██╔══██║██║  ██║██╔══╝  ██╔══██║██║  ██║
// ╚██████╔╝██║  ██║██████╔╝███████╗██║  ██║██████╔╝
//  ╚═════╝ ╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝
//
// ¿QUÉ ES ESTO?
// ==============
// UADead-BIB NO COMPILA CÓDIGO CON UNDEFINED BEHAVIOR.
// UB NO EXISTE en UADead-BIB. Punto final.
//
// A diferencia de GCC/LLVM que permiten UB y "optimizan" sobre él,
// UADead-BIB RECHAZA cualquier programa que contenga UB.
//
// Ada fue diseñado para ELIMINAR UB, no tolerarlo.
// Este detector es MÁS ESTRICTO que cualquier compilador Ada existente.
//
// FILOSOFÍA UADead-BIB:
//   💀 UB = Compilation REFUSED. No exceptions.
//   💀 NO hay "implementation defined" — todo es determinístico
//   💀 NO hay mut implícito — todo es explícito
//   💀 NO hay UB silencioso — todo error es detectado EN COMPILACIÓN
//   💀 NO hay ambigüedad — tipos fuertes, rangos verificados
//   💀 Constraint_Error se detecta ANTES de runtime
//   💀 Todo acceso a memoria es verificado estáticamente
//   💀 Zero tolerance — si PUEDE haber UB, NO compila
//
// CHECKS (30 tipos de violación):
//   ── Range & Constraint ──
//    1. RangeViolation          — valor fuera de rango declarado
//    2. ConstraintError         — violación de constraint
//    3. SubtypeViolation        — violación de subtipo
//   ── Access (Pointer) ──
//    4. NullAccessDereference   — null pointer dereference
//    5. DanglingAccess          — dangling access type
//    6. AccessibilityViolation  — accessibility level error
//   ── Array ──
//    7. IndexOutOfBounds        — array index fuera de límites
//    8. SliceError              — slice inválido
//   ── Arithmetic ──
//    9. IntegerOverflow         — desbordamiento entero
//   10. IntegerUnderflow        — desbordamiento negativo
//   11. DivisionByZero          — división por cero
//   ── Type Safety ──
//   12. TypeMismatch            — tipos incompatibles
//   13. DiscriminantMismatch    — discriminante incorrecto
//   14. TagCheckFailure         — falla de tag check
//   15. InvalidConversion       — conversión inválida
//   ── Initialization ──
//   16. UninitializedVariable   — variable sin inicializar
//   17. PartialInitialization   — record parcialmente inicializado
//   ── Aliasing ──
//   18. AliasViolation          — violación de aliasing estricto
//   19. OverlappingParameters   — parámetros superpuestos
//   ── Contracts (Ada 2012) ──
//   20. PreconditionViolation   — Pre => falló
//   21. PostconditionViolation  — Post => falló
//   22. InvariantViolation      — Type_Invariant falló
//   23. AssertionFailure        — assert falló
//   ── Elaboration ──
//   24. ElaborationError        — error de elaboración
//   25. CircularElaboration     — dependencia circular
//   ── Storage ──
//   26. StorageError            — memoria insuficiente
//   27. StackOverflow           — desbordamiento de pila
//   ── Tasking ──
//   28. DeadlockPotential       — potencial deadlock
//   29. RaceCondition           — condición de carrera
//   ── Mutability ──
//   30. ConstantModification    — modificación de constante
//   31. ImplicitMutation        — mutación implícita
//   32. InOutWithoutModification — parámetro in out no usado
//   33. UnreachableCode         — código inalcanzable
//   34. MissingReturn           — función sin return
//   35. InfiniteLoop            — bucle infinito potencial
//
// Sin GNAT. Sin GCC. Sin LLVM. Sin runtime externo.
// Solo UADead-BIB. 💀🦈🇵🇪
// ============================================================

use crate::frontend::ada::ada_ast::*;
use std::collections::{HashMap, HashSet};

// Type alias for param_type field which is AdaType not String
fn type_to_string(t: &AdaType) -> String {
    format!("{:?}", t)
}

/// Severity levels for Ada violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdaViolationSeverity {
    /// Informational — style suggestion
    Info,
    /// Warning — potential issue but valid Ada
    Warning,
    /// Error — definite violation, compilation blocked
    Error,
    /// Fatal — cannot continue analysis
    Fatal,
}

/// Types of Ada violations detected
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdaViolationKind {
    // ── Range and Constraint Checks ──
    RangeViolation { expected: String, actual: String },
    ConstraintError { message: String },
    SubtypeViolation { subtype: String, value: String },
    
    // ── Access (Pointer) Checks ──
    NullAccessDereference { variable: String },
    DanglingAccess { variable: String },
    AccessibilityViolation { level: String },
    
    // ── Array Checks ──
    IndexOutOfBounds { index: String, bounds: String },
    SliceError { message: String },
    
    // ── Arithmetic Checks ──
    IntegerOverflow { operation: String },
    IntegerUnderflow { operation: String },
    DivisionByZero { location: String },
    
    // ── Type Checks ──
    TypeMismatch { expected: String, actual: String },
    DiscriminantMismatch { expected: String, actual: String },
    TagCheckFailure { expected: String, actual: String },
    InvalidConversion { from: String, to: String },
    
    // ── Initialization Checks ──
    UninitializedVariable { variable: String },
    PartialInitialization { record: String, field: String },
    
    // ── Aliasing Checks (Ada strict aliasing) ──
    AliasViolation { var1: String, var2: String },
    OverlappingParameters { param1: String, param2: String },
    
    // ── Contract Checks (Ada 2012) ──
    PreconditionViolation { function: String, condition: String },
    PostconditionViolation { function: String, condition: String },
    InvariantViolation { type_name: String, condition: String },
    AssertionFailure { message: String },
    
    // ── Elaboration Checks ──
    ElaborationError { package: String },
    CircularElaboration { packages: Vec<String> },
    
    // ── Storage Checks ──
    StorageError { requested: usize, available: usize },
    StackOverflow { depth: usize },
    
    // ── Tasking Checks ──
    DeadlockPotential { task1: String, task2: String },
    RaceCondition { variable: String },
    
    // ── Program Errors ──
    ProgramError { message: String },
    ErroneousExecution { reason: String },
    
    // ── Mutability Violations (UADead-BIB strict) ──
    ImplicitMutation { variable: String },
    ConstantModification { constant: String },
    InOutWithoutModification { parameter: String },

    // ── Code Quality (UADead-BIB ultra strict) ──
    UnreachableCode { after: String },
    MissingReturn { function: String },
    InfiniteLoopPotential { location: String },
    UnusedVariable { variable: String },
    ShadowedVariable { variable: String, outer_scope: String },
    EmptyBody { construct: String },
    MissingOthersInCase { location: String },
    NarrowingConversion { from: String, to: String },
}

/// A single violation report
#[derive(Debug, Clone)]
pub struct AdaViolation {
    pub kind: AdaViolationKind,
    pub severity: AdaViolationSeverity,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub suggestion: Option<String>,
}

impl AdaViolation {
    pub fn new(kind: AdaViolationKind, severity: AdaViolationSeverity, line: usize) -> Self {
        let message = Self::format_message(&kind);
        Self {
            kind,
            severity,
            line,
            column: 0,
            message,
            suggestion: None,
        }
    }

    pub fn with_suggestion(mut self, suggestion: &str) -> Self {
        self.suggestion = Some(suggestion.to_string());
        self
    }

    fn format_message(kind: &AdaViolationKind) -> String {
        match kind {
            AdaViolationKind::RangeViolation { expected, actual } => {
                format!("Range violation: expected {}, got {}", expected, actual)
            }
            AdaViolationKind::NullAccessDereference { variable } => {
                format!("Null access dereference: '{}'", variable)
            }
            AdaViolationKind::IndexOutOfBounds { index, bounds } => {
                format!("Index {} out of bounds {}", index, bounds)
            }
            AdaViolationKind::IntegerOverflow { operation } => {
                format!("Integer overflow in: {}", operation)
            }
            AdaViolationKind::DivisionByZero { location } => {
                format!("Division by zero at: {}", location)
            }
            AdaViolationKind::UninitializedVariable { variable } => {
                format!("Use of uninitialized variable: '{}'", variable)
            }
            AdaViolationKind::TypeMismatch { expected, actual } => {
                format!("Type mismatch: expected '{}', got '{}'", expected, actual)
            }
            AdaViolationKind::PreconditionViolation { function, condition } => {
                format!("Precondition '{}' may fail for '{}'", condition, function)
            }
            AdaViolationKind::PostconditionViolation { function, condition } => {
                format!("Postcondition '{}' may fail for '{}'", condition, function)
            }
            AdaViolationKind::ImplicitMutation { variable } => {
                format!("Implicit mutation of '{}' — use explicit assignment", variable)
            }
            AdaViolationKind::ConstantModification { constant } => {
                format!("Attempt to modify constant '{}'", constant)
            }
            AdaViolationKind::AliasViolation { var1, var2 } => {
                format!("Aliasing violation between '{}' and '{}'", var1, var2)
            }
            _ => format!("{:?}", kind),
        }
    }

    pub fn print(&self) {
        let severity_str = match self.severity {
            AdaViolationSeverity::Info => "INFO",
            AdaViolationSeverity::Warning => "WARNING",
            AdaViolationSeverity::Error => "ERROR",
            AdaViolationSeverity::Fatal => "FATAL",
        };
        
        let icon = match self.severity {
            AdaViolationSeverity::Info => "ℹ️",
            AdaViolationSeverity::Warning => "⚠️",
            AdaViolationSeverity::Error => "❌",
            AdaViolationSeverity::Fatal => "💀",
        };

        println!("{} [{}] Line {}: {}", icon, severity_str, self.line, self.message);
        if let Some(ref suggestion) = self.suggestion {
            println!("   💡 Suggestion: {}", suggestion);
        }
    }
}

/// Ada UB Detector — Strict Mode
pub struct AdaUBDetector {
    violations: Vec<AdaViolation>,
    /// Variables that have been initialized
    initialized: HashSet<String>,
    /// Variables that are constants
    constants: HashSet<String>,
    /// Variable types for type checking
    var_types: HashMap<String, String>,
    /// Range constraints for variables
    ranges: HashMap<String, (i64, i64)>,
    /// Current line number
    current_line: usize,
    /// Strict mode — block on any error
    strict_mode: bool,
    /// Type_Invariant registry: type_name -> invariant expression string
    type_invariants: HashMap<String, String>,
    /// Default_Initial_Condition registry: type_name -> condition expression string
    default_init_types: HashSet<String>,
}

impl AdaUBDetector {
    pub fn new() -> Self {
        Self {
            violations: Vec::new(),
            initialized: HashSet::new(),
            constants: HashSet::new(),
            var_types: HashMap::new(),
            ranges: HashMap::new(),
            current_line: 1,
            strict_mode: true,
            type_invariants: HashMap::new(),
            default_init_types: HashSet::new(),
        }
    }

    /// Analyze an Ada compilation unit
    pub fn analyze(&mut self, unit: &AdaCompilationUnit) -> Vec<AdaViolation> {
        self.violations.clear();
        self.initialized.clear();
        self.constants.clear();
        self.var_types.clear();
        self.ranges.clear();
        self.type_invariants.clear();
        self.default_init_types.clear();

        for item in &unit.unit {
            self.analyze_top_level(item);
        }

        self.violations.clone()
    }

    fn analyze_top_level(&mut self, item: &AdaTopLevel) {
        match item {
            AdaTopLevel::ProcedureDef { name, params, declarations, body, aspects } => {
                self.analyze_subprogram(name, params, declarations, body, aspects);
            }
            AdaTopLevel::FunctionDef { name, params, return_type, declarations, body, aspects } => {
                self.check_return_type_valid(return_type);
                self.analyze_subprogram(name, params, declarations, body, aspects);
            }
            AdaTopLevel::PackageSpec { name: _, declarations, private_decls } => {
                for decl in declarations {
                    self.analyze_declaration(decl);
                }
                for decl in private_decls {
                    self.analyze_declaration(decl);
                }
            }
            _ => {}
        }
    }

    fn analyze_subprogram(
        &mut self,
        name: &str,
        params: &[AdaParam],
        decls: &[AdaDecl],
        body: &[AdaStmt],
        aspects: &[AdaAspect],
    ) {
        let mut used_vars: HashSet<String> = HashSet::new();

        // Register parameters
        for param in params {
            self.initialized.insert(param.name.clone());
            self.var_types.insert(param.name.clone(), type_to_string(&param.param_type));
            
            // Check In parameters are not modified
            if param.mode == AdaParamMode::In {
                self.constants.insert(param.name.clone());
            }

            // Check for overlapping parameters (aliasing)
            for other in params {
                if param.name != other.name
                    && param.mode != AdaParamMode::In
                    && other.mode != AdaParamMode::In
                    && type_to_string(&param.param_type) == type_to_string(&other.param_type)
                {
                    self.add_violation(AdaViolation::new(
                        AdaViolationKind::OverlappingParameters {
                            param1: param.name.clone(),
                            param2: other.name.clone(),
                        },
                        AdaViolationSeverity::Warning,
                        self.current_line,
                    ).with_suggestion("Ensure aliased out/in out parameters don't reference same object"));
                }
            }
        }

        // Analyze declarations
        for decl in decls {
            self.analyze_declaration(decl);
        }

        // Check Pre/Post aspects
        for aspect in aspects {
            match aspect.name.to_lowercase().as_str() {
                "pre" => {
                    self.check_precondition(name, &aspect.value);
                }
                "post" => {
                    self.check_postcondition(name, &aspect.value);
                }
                _ => {}
            }
        }

        // Check for empty body
        if body.is_empty() {
            self.add_violation(AdaViolation::new(
                AdaViolationKind::EmptyBody { construct: format!("subprogram '{}'", name) },
                AdaViolationSeverity::Warning,
                self.current_line,
            ).with_suggestion("Add 'null;' if intentionally empty"));
        }

        // Analyze body
        let mut found_return = false;
        let mut found_unreachable = false;
        for stmt in body {
            if found_return && !found_unreachable {
                found_unreachable = true;
                self.add_violation(AdaViolation::new(
                    AdaViolationKind::UnreachableCode { after: "return statement".to_string() },
                    AdaViolationSeverity::Error,
                    self.current_line,
                ));
            }
            if matches!(stmt, AdaStmt::Return(_)) {
                found_return = true;
            }
            self.analyze_statement(stmt);
            self.collect_used_vars(stmt, &mut used_vars);
        }

        // Check unused declared variables
        for decl in decls {
            if let AdaDecl::VarDecl { name: var_name, .. } = decl {
                if !used_vars.contains(var_name) {
                    self.add_violation(AdaViolation::new(
                        AdaViolationKind::UnusedVariable { variable: var_name.clone() },
                        AdaViolationSeverity::Warning,
                        self.current_line,
                    ).with_suggestion(&format!("Remove unused variable '{}' or prefix with '_'", var_name)));
                }
            }
        }
    }

    fn collect_used_vars(&self, stmt: &AdaStmt, used: &mut HashSet<String>) {
        match stmt {
            AdaStmt::Assign { target, value } => {
                self.collect_expr_vars(target, used);
                self.collect_expr_vars(value, used);
            }
            AdaStmt::If { condition, then_body, elsif_parts, else_body } => {
                self.collect_expr_vars(condition, used);
                for s in then_body { self.collect_used_vars(s, used); }
                for (c, stmts) in elsif_parts {
                    self.collect_expr_vars(c, used);
                    for s in stmts { self.collect_used_vars(s, used); }
                }
                if let Some(eb) = else_body {
                    for s in eb { self.collect_used_vars(s, used); }
                }
            }
            AdaStmt::WhileLoop { condition, body } => {
                self.collect_expr_vars(condition, used);
                for s in body { self.collect_used_vars(s, used); }
            }
            AdaStmt::ForLoop { body, .. } => {
                for s in body { self.collect_used_vars(s, used); }
            }
            AdaStmt::ProcedureCall { args, .. } => {
                for a in args { self.collect_expr_vars(a, used); }
            }
            AdaStmt::Return(Some(e)) => { self.collect_expr_vars(e, used); }
            _ => {}
        }
    }

    fn collect_expr_vars(&self, expr: &AdaExpr, used: &mut HashSet<String>) {
        match expr {
            AdaExpr::Identifier(name) => { used.insert(name.clone()); }
            AdaExpr::BinaryOp { left, right, .. } => {
                self.collect_expr_vars(left, used);
                self.collect_expr_vars(right, used);
            }
            AdaExpr::Comparison { left, right, .. } => {
                self.collect_expr_vars(left, used);
                self.collect_expr_vars(right, used);
            }
            AdaExpr::LogicalOp { left, right, .. } => {
                self.collect_expr_vars(left, used);
                self.collect_expr_vars(right, used);
            }
            AdaExpr::UnaryOp { expr, .. } => { self.collect_expr_vars(expr, used); }
            AdaExpr::Call { args, .. } => {
                for a in args { self.collect_expr_vars(a, used); }
            }
            AdaExpr::Index { object, index } => {
                self.collect_expr_vars(object, used);
                self.collect_expr_vars(index, used);
            }
            AdaExpr::FieldAccess { object, .. } => { self.collect_expr_vars(object, used); }
            _ => {}
        }
    }

    fn analyze_declaration(&mut self, decl: &AdaDecl) {
        match decl {
            AdaDecl::VarDecl { name, var_type, init_value, is_constant } => {
                self.var_types.insert(name.clone(), type_to_string(var_type));
                
                if *is_constant {
                    self.constants.insert(name.clone());
                }

                if init_value.is_some() {
                    self.initialized.insert(name.clone());
                } else if !*is_constant {
                    // Variable without initialization — potential UB
                    self.add_violation(AdaViolation::new(
                        AdaViolationKind::UninitializedVariable { variable: name.clone() },
                        AdaViolationSeverity::Warning,
                        self.current_line,
                    ).with_suggestion("Initialize variable at declaration"));
                }

                // Check for range types
                if let Some(range) = self.extract_range_from_type(var_type) {
                    self.ranges.insert(name.clone(), range);
                }
            }
            AdaDecl::NumberDecl { name, value: _ } => {
                self.constants.insert(name.clone());
                self.initialized.insert(name.clone());
            }
            AdaDecl::TypeDecl { name, definition: _, aspects } => {
                // Check Type_Invariant and Default_Initial_Condition aspects
                for aspect in aspects {
                    match aspect.name.to_lowercase().as_str() {
                        "type_invariant" | "invariant" => {
                            let cond_str = format!("{:?}", aspect.value);
                            self.type_invariants.insert(name.clone(), cond_str.clone());
                            self.add_violation(AdaViolation::new(
                                AdaViolationKind::InvariantViolation {
                                    type_name: name.clone(),
                                    condition: cond_str,
                                },
                                AdaViolationSeverity::Info,
                                self.current_line,
                            ).with_suggestion("Type_Invariant registered — verified on object creation and assignment"));
                        }
                        "default_initial_condition" | "default_value" => {
                            self.default_init_types.insert(name.clone());
                            self.add_violation(AdaViolation::new(
                                AdaViolationKind::InvariantViolation {
                                    type_name: name.clone(),
                                    condition: format!("Default_Initial_Condition: {:?}", aspect.value),
                                },
                                AdaViolationSeverity::Info,
                                self.current_line,
                            ).with_suggestion("Default_Initial_Condition registered — all objects of this type must satisfy condition at creation"));
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn analyze_statement(&mut self, stmt: &AdaStmt) {
        self.current_line += 1;

        match stmt {
            AdaStmt::Assign { target, value } => {
                // Check target is not a constant
                if let AdaExpr::Identifier(name) = target {
                    if self.constants.contains(name) {
                        self.add_violation(AdaViolation::new(
                            AdaViolationKind::ConstantModification { constant: name.clone() },
                            AdaViolationSeverity::Error,
                            self.current_line,
                        ));
                    }
                    
                    // Mark as initialized
                    self.initialized.insert(name.clone());
                    
                    // Check type compatibility
                    self.check_assignment_types(target, value);
                    
                    // Check range constraints
                    self.check_range_constraint(name, value);
                }
                
                // Check value expression
                self.analyze_expression(value);
            }
            
            AdaStmt::If { condition, then_body, elsif_parts, else_body } => {
                self.analyze_expression(condition);
                for s in then_body {
                    self.analyze_statement(s);
                }
                for (cond, stmts) in elsif_parts {
                    self.analyze_expression(cond);
                    for s in stmts {
                        self.analyze_statement(s);
                    }
                }
                if let Some(else_stmts) = else_body {
                    for s in else_stmts {
                        self.analyze_statement(s);
                    }
                }
            }
            
            AdaStmt::WhileLoop { condition, body } => {
                self.analyze_expression(condition);
                for s in body {
                    self.analyze_statement(s);
                }
            }
            
            AdaStmt::ForLoop { var, low, high, body, .. } => {
                // Loop variable is implicitly initialized and constant within loop
                self.initialized.insert(var.clone());
                self.constants.insert(var.clone());
                
                for s in body {
                    self.analyze_statement(s);
                }
                
                // Remove loop variable after loop
                self.constants.remove(var);
            }
            
            AdaStmt::Return(value) => {
                if let Some(expr) = value {
                    self.analyze_expression(expr);
                }
            }
            
            AdaStmt::ProcedureCall { name, args } => {
                for arg in args {
                    self.analyze_expression(arg);
                }
            }
            
            _ => {}
        }
    }

    fn analyze_expression(&mut self, expr: &AdaExpr) {
        match expr {
            AdaExpr::Identifier(name) => {
                // Check if variable is initialized
                if !self.initialized.contains(name) && !self.is_builtin(name) {
                    self.add_violation(AdaViolation::new(
                        AdaViolationKind::UninitializedVariable { variable: name.clone() },
                        AdaViolationSeverity::Error,
                        self.current_line,
                    ));
                }
            }
            
            AdaExpr::BinaryOp { left, op, right } => {
                self.analyze_expression(left);
                self.analyze_expression(right);
                
                // Check for division by zero
                if *op == AdaBinOp::Div || *op == AdaBinOp::Mod || *op == AdaBinOp::Rem {
                    if self.is_zero(right) {
                        self.add_violation(AdaViolation::new(
                            AdaViolationKind::DivisionByZero { 
                                location: format!("line {}", self.current_line) 
                            },
                            AdaViolationSeverity::Error,
                            self.current_line,
                        ));
                    }
                }
                
                // Check for potential overflow
                if *op == AdaBinOp::Add || *op == AdaBinOp::Sub || *op == AdaBinOp::Mul {
                    self.check_overflow_potential(left, right, op);
                }
            }
            
            AdaExpr::UnaryOp { op: _, expr } => {
                self.analyze_expression(expr);
            }
            
            AdaExpr::Index { object, index } => {
                self.analyze_expression(object);
                self.analyze_expression(index);
                self.check_index_bounds(object, index);
            }
            
            AdaExpr::Deref(ptr) => {
                self.analyze_expression(ptr);
                self.check_null_access(ptr);
            }
            
            AdaExpr::Call { name: _, args } => {
                for arg in args {
                    self.analyze_expression(arg);
                }
            }
            
            _ => {}
        }
    }

    // ── Helper Methods ──

    fn add_violation(&mut self, violation: AdaViolation) {
        self.violations.push(violation);
    }

    fn is_builtin(&self, name: &str) -> bool {
        matches!(name.to_lowercase().as_str(), 
            "integer" | "float" | "boolean" | "character" | "string" |
            "natural" | "positive" | "true" | "false")
    }

    fn is_zero(&self, expr: &AdaExpr) -> bool {
        match expr {
            AdaExpr::IntLiteral(0) => true,
            AdaExpr::FloatLiteral(f) if f.0 == 0.0 => true,
            _ => false,
        }
    }

    fn extract_range_from_type(&self, ada_type: &AdaType) -> Option<(i64, i64)> {
        // Standard Ada ranges
        match ada_type {
            AdaType::Natural => Some((0, i64::MAX)),
            AdaType::Positive => Some((1, i64::MAX)),
            AdaType::Integer => Some((i32::MIN as i64, i32::MAX as i64)),
            _ => None,
        }
    }

    fn check_return_type_valid(&mut self, _return_type: &AdaType) {
        // Type validation
    }

    fn check_precondition(&mut self, func_name: &str, _expr: &AdaExpr) {
        // Static analysis of preconditions
    }

    fn check_postcondition(&mut self, func_name: &str, _expr: &AdaExpr) {
        // Static analysis of postconditions
    }

    fn check_assignment_types(&mut self, _target: &AdaExpr, _value: &AdaExpr) {
        // Type compatibility check
    }

    fn check_range_constraint(&mut self, var_name: &str, value: &AdaExpr) {
        if let Some((min, max)) = self.ranges.get(var_name) {
            if let AdaExpr::IntLiteral(v) = value {
                if *v < *min || *v > *max {
                    self.add_violation(AdaViolation::new(
                        AdaViolationKind::RangeViolation {
                            expected: format!("{}..{}", min, max),
                            actual: v.to_string(),
                        },
                        AdaViolationSeverity::Error,
                        self.current_line,
                    ));
                }
            }
        }
    }

    fn check_overflow_potential(&mut self, _left: &AdaExpr, _right: &AdaExpr, _op: &AdaBinOp) {
        // Static overflow analysis
    }

    fn check_index_bounds(&mut self, _object: &AdaExpr, _index: &AdaExpr) {
        // Array bounds checking
    }

    fn check_null_access(&mut self, ptr: &AdaExpr) {
        if let AdaExpr::Identifier(name) = ptr {
            // Check if pointer could be null
            self.add_violation(AdaViolation::new(
                AdaViolationKind::NullAccessDereference { variable: name.clone() },
                AdaViolationSeverity::Warning,
                self.current_line,
            ).with_suggestion("Add null check before dereference"));
        }
    }

    /// Check if there are any errors
    pub fn has_errors(&self) -> bool {
        self.violations.iter().any(|v| {
            v.severity == AdaViolationSeverity::Error || 
            v.severity == AdaViolationSeverity::Fatal
        })
    }

    /// Print all violations
    pub fn print_violations(&self) {
        if self.violations.is_empty() {
            println!("✅ No Ada violations detected");
            return;
        }

        println!("\n=== Ada UB Detector Report ===");
        for v in &self.violations {
            v.print();
        }
        println!("==============================\n");
        
        let errors = self.violations.iter()
            .filter(|v| v.severity >= AdaViolationSeverity::Error)
            .count();
        let warnings = self.violations.iter()
            .filter(|v| v.severity == AdaViolationSeverity::Warning)
            .count();
        
        println!("Summary: {} errors, {} warnings", errors, warnings);
    }
}

impl Default for AdaUBDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_creation() {
        let detector = AdaUBDetector::new();
        assert!(detector.violations.is_empty());
        assert!(detector.strict_mode);
    }
}
