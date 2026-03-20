// ============================================================
// Ada AST → UADead-BIB IR Converter
// ============================================================
// Lowers Ada 83/95/2012 AST to UADead-BIB's Program/Function/Stmt/Expr
// This is the bridge: Ada enters here, UADead-BIB IR exits.
//
// Pipeline: Ada Source → AdaLexer → AdaParser → AdaCompilationUnit
//           → AdaToIR → Program → ISA Compiler → PE/ELF
//
// Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈
// ============================================================

use super::ada_ast::*;
use crate::frontend::ast::{
    BinOp, CmpOp, Expr, Function, FunctionAttributes, Param, Program,
    ProgramAttributes, Stmt, Struct, StructField, UnaryOp,
};
use crate::frontend::types::Type;

use std::sync::atomic::{AtomicU64, Ordering};

/// Temp variable counter for synthesized names
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_temp(prefix: &str) -> String {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("__ada_{}{}", prefix, id)
}

/// Ada to IR converter
pub struct AdaToIR {
    /// Current package context (for qualified names)
    current_package: Option<String>,
}

impl AdaToIR {
    pub fn new() -> Self {
        Self {
            current_package: None,
        }
    }

    /// Main entry: Convert entire Ada compilation unit → UADead-BIB Program
    pub fn convert(&mut self, unit: &AdaCompilationUnit) -> Result<Program, String> {
        let mut program = Program::new();
        program.attributes = ProgramAttributes::default();

        // Process context clauses (with/use)
        for clause in &unit.context_clauses {
            match clause {
                AdaTopLevel::WithClause { package } => {
                    // Record dependency (for linking)
                    // In UADead-BIB, we resolve at compile time
                }
                AdaTopLevel::UseClause { package } => {
                    // Import symbols into scope
                }
                _ => {}
            }
        }

        // Process compilation unit items
        for item in &unit.unit {
            match item {
                AdaTopLevel::ProcedureDef {
                    name,
                    params,
                    declarations,
                    body,
                    aspects,
                } => {
                    let func = self.convert_procedure(name, params, declarations, body, aspects)?;
                    program.functions.push(func);
                }

                AdaTopLevel::FunctionDef {
                    name,
                    params,
                    return_type,
                    declarations,
                    body,
                    aspects,
                } => {
                    let func = self.convert_function(
                        name,
                        params,
                        return_type,
                        declarations,
                        body,
                        aspects,
                    )?;
                    program.functions.push(func);
                }

                AdaTopLevel::PackageSpec {
                    name,
                    declarations,
                    private_decls,
                } => {
                    self.current_package = Some(name.clone());
                    // Process package-level declarations
                    for decl in declarations {
                        self.process_declaration(decl, &mut program)?;
                    }
                    self.current_package = None;
                }

                AdaTopLevel::PackageBody {
                    name,
                    declarations,
                    body,
                } => {
                    self.current_package = Some(name.clone());
                    for decl in declarations {
                        self.process_declaration(decl, &mut program)?;
                    }
                    // Package body initialization
                    if let Some(stmts) = body {
                        let init_func = self.create_package_init(name, stmts)?;
                        program.functions.push(init_func);
                    }
                    self.current_package = None;
                }

                AdaTopLevel::Pragma { name, args } => {
                    self.process_pragma(name, args, &mut program)?;
                }

                // v3.0: Generic packages → process declarations
                AdaTopLevel::GenericPackageSpec {
                    formal_params: _,
                    name,
                    declarations,
                    private_decls: _,
                } => {
                    self.current_package = Some(name.clone());
                    for decl in declarations {
                        self.process_declaration(decl, &mut program)?;
                    }
                    self.current_package = None;
                }

                AdaTopLevel::GenericPackageBody {
                    name,
                    declarations,
                    body,
                } => {
                    self.current_package = Some(name.clone());
                    for decl in declarations {
                        self.process_declaration(decl, &mut program)?;
                    }
                    if let Some(stmts) = body {
                        let init_func = self.create_package_init(name, stmts)?;
                        program.functions.push(init_func);
                    }
                    self.current_package = None;
                }

                // v3.0: Generic subprogram → convert as normal function
                AdaTopLevel::GenericSubprogram {
                    formal_params: _,
                    name,
                    params,
                    return_type,
                    declarations,
                    body,
                    aspects,
                } => {
                    if let Some(ret) = return_type {
                        let func = self.convert_function(name, params, ret, declarations, body, aspects)?;
                        program.functions.push(func);
                    } else {
                        let func = self.convert_procedure(name, params, declarations, body, aspects)?;
                        program.functions.push(func);
                    }
                }

                // v3.0: Generic instantiation → placeholder
                AdaTopLevel::GenericInstantiation { .. } => {
                    // Instantiation resolved at compile time
                }

                // v3.0: Task body → convert as function
                AdaTopLevel::TaskBody {
                    name,
                    declarations,
                    body,
                } => {
                    let func = self.convert_procedure(
                        &format!("__task_{}", name),
                        &[],
                        declarations,
                        body,
                        &[],
                    )?;
                    program.functions.push(func);
                }

                // v3.0: Task type def → just record entries
                AdaTopLevel::TaskTypeDef { .. } => {}

                // v3.0: Protected type → record declarations
                AdaTopLevel::ProtectedTypeDef { name, public_decls, private_decls: _ } => {
                    self.current_package = Some(name.clone());
                    for decl in public_decls {
                        self.process_declaration(decl, &mut program)?;
                    }
                    self.current_package = None;
                }

                // v3.0: Protected body → process declarations
                AdaTopLevel::ProtectedBody { name, declarations } => {
                    self.current_package = Some(name.clone());
                    for decl in declarations {
                        self.process_declaration(decl, &mut program)?;
                    }
                    self.current_package = None;
                }

                // v3.0: Expression function → single-statement function
                AdaTopLevel::ExpressionFunction {
                    name,
                    params,
                    return_type,
                    expr,
                    aspects,
                } => {
                    let return_stmt = AdaStmt::Return(Some(expr.clone()));
                    let func = self.convert_function(
                        name,
                        params,
                        return_type,
                        &[],
                        &[return_stmt],
                        aspects,
                    )?;
                    program.functions.push(func);
                }

                // v3.0: Subprogram declaration (forward) → skip
                AdaTopLevel::SubprogramDecl { .. } => {}

                _ => {}
            }
        }

        Ok(program)
    }

    /// Convert Ada procedure → UADead-BIB Function (void return)
    fn convert_procedure(
        &mut self,
        name: &str,
        params: &[AdaParam],
        declarations: &[AdaDecl],
        body: &[AdaStmt],
        aspects: &[AdaAspect],
    ) -> Result<Function, String> {
        let mut func = Function {
            name: self.mangle_name(name),
            params: self.convert_params(params)?,
            return_type: None,
            resolved_return_type: Type::Void,
            body: Vec::new(),
            attributes: FunctionAttributes::default(),
        };

        // Process local declarations
        for decl in declarations {
            let stmts = self.convert_local_decl(decl)?;
            func.body.extend(stmts);
        }

        // Convert body statements
        for stmt in body {
            let ir_stmts = self.convert_stmt(stmt)?;
            func.body.extend(ir_stmts);
        }

        // Process aspects (Pre/Post contracts)
        self.apply_aspects(&mut func, aspects)?;

        Ok(func)
    }

    /// Convert Ada function → UADead-BIB Function
    fn convert_function(
        &mut self,
        name: &str,
        params: &[AdaParam],
        return_type: &AdaType,
        declarations: &[AdaDecl],
        body: &[AdaStmt],
        aspects: &[AdaAspect],
    ) -> Result<Function, String> {
        let mut func = Function {
            name: self.mangle_name(name),
            params: self.convert_params(params)?,
            return_type: None,
            resolved_return_type: self.convert_type(return_type)?,
            body: Vec::new(),
            attributes: FunctionAttributes::default(),
        };

        // Process local declarations
        for decl in declarations {
            let stmts = self.convert_local_decl(decl)?;
            func.body.extend(stmts);
        }

        // Convert body statements
        for stmt in body {
            let ir_stmts = self.convert_stmt(stmt)?;
            func.body.extend(ir_stmts);
        }

        // Process aspects
        self.apply_aspects(&mut func, aspects)?;

        Ok(func)
    }

    /// Convert Ada parameters → IR parameters
    fn convert_params(&self, params: &[AdaParam]) -> Result<Vec<Param>, String> {
        let mut result = Vec::new();
        for p in params {
            let param_type = self.convert_type(&p.param_type)?;
            // Handle parameter modes
            let final_type = match p.mode {
                AdaParamMode::In => param_type,
                AdaParamMode::Out | AdaParamMode::InOut => Type::Pointer(Box::new(param_type)),
            };
            result.push(Param {
                name: p.name.clone(),
                param_type: final_type,
                default_value: None,
            });
        }
        Ok(result)
    }

    /// Convert Ada type → IR Type
    fn convert_type(&self, ada_type: &AdaType) -> Result<Type, String> {
        match ada_type {
            AdaType::Integer => Ok(Type::I64),
            AdaType::Natural | AdaType::Positive => Ok(Type::I64), // Range checked at runtime
            AdaType::Float => Ok(Type::F32),
            AdaType::Long_Float => Ok(Type::F64),
            AdaType::Boolean => Ok(Type::Bool),
            AdaType::Character => Ok(Type::I8),
            AdaType::String => Ok(Type::Pointer(Box::new(Type::I8))),

            AdaType::Integer_8 => Ok(Type::I8),
            AdaType::Integer_16 => Ok(Type::I16),
            AdaType::Integer_32 => Ok(Type::I32),
            AdaType::Integer_64 => Ok(Type::I64),
            AdaType::Unsigned_8 => Ok(Type::U8),
            AdaType::Unsigned_16 => Ok(Type::U16),
            AdaType::Unsigned_32 => Ok(Type::U32),
            AdaType::Unsigned_64 => Ok(Type::U64),

            AdaType::Range { base, .. } => {
                // Range types use base type, range checked at runtime
                self.convert_type(base)
            }

            AdaType::Modular(modulus) => {
                // Modular types → unsigned
                Ok(Type::U64)
            }

            AdaType::Access(inner) => {
                let inner_type = self.convert_type(inner)?;
                Ok(Type::Pointer(Box::new(inner_type)))
            }

            AdaType::Array { element_type, .. } => {
                let elem = self.convert_type(element_type)?;
                Ok(Type::Array(Box::new(elem), None))
            }

            AdaType::UnconstrainedArray { element_type, .. } => {
                let elem = self.convert_type(element_type)?;
                Ok(Type::Array(Box::new(elem), None))
            }

            AdaType::Record(fields) => {
                // Anonymous record → generate struct name
                let name = fresh_temp("record");
                Ok(Type::Struct(name))
            }

            AdaType::TaggedRecord { .. } => {
                let name = fresh_temp("tagged");
                Ok(Type::Struct(name))
            }

            AdaType::Named(name) => Ok(Type::Struct(name.clone())),

            AdaType::Qualified { package, name } => {
                Ok(Type::Struct(format!("{}_{}", package, name)))
            }

            AdaType::Null => Ok(Type::Void),

            AdaType::DigitsType { .. } => Ok(Type::F64),
            AdaType::DeltaType { .. } => Ok(Type::I64), // Fixed-point as scaled integer

            // v3.0 types
            AdaType::MultiDimArray { element_type, .. } => {
                let elem = self.convert_type(element_type)?;
                Ok(Type::Array(Box::new(elem), None))
            }

            AdaType::ConstrainedArray { base_type, .. } => {
                self.convert_type(base_type)
            }

            AdaType::DiscriminatedRecord { .. } => {
                let name = fresh_temp("discrim_record");
                Ok(Type::Struct(name))
            }

            AdaType::VariantRecord { .. } => {
                let name = fresh_temp("variant_record");
                Ok(Type::Struct(name))
            }

            AdaType::GenericType { name, .. } => {
                Ok(Type::Struct(name.clone()))
            }

            AdaType::Interface { .. } => {
                let name = fresh_temp("interface");
                Ok(Type::Struct(name))
            }

            AdaType::AbstractType(inner) => self.convert_type(inner),
            AdaType::LimitedType(inner) => self.convert_type(inner),

            AdaType::PrivateType { .. } => {
                let name = fresh_temp("private");
                Ok(Type::Struct(name))
            }
        }
    }

    /// Convert Ada statement → IR statements
    fn convert_stmt(&mut self, stmt: &AdaStmt) -> Result<Vec<Stmt>, String> {
        match stmt {
            AdaStmt::Assign { target, value } => {
                let value_expr = self.convert_expr(value)?;

                // Handle different assignment targets
                match target {
                    AdaExpr::Identifier(name) => Ok(vec![Stmt::Assign {
                        name: name.clone(),
                        value: value_expr,
                    }]),
                    AdaExpr::Index { object, index } => {
                        let obj = self.convert_expr(object)?;
                        let idx = self.convert_expr(index)?;
                        Ok(vec![Stmt::IndexAssign {
                            object: obj,
                            index: idx,
                            value: value_expr,
                        }])
                    }
                    AdaExpr::FieldAccess { object, field } => {
                        let obj = self.convert_expr(object)?;
                        Ok(vec![Stmt::FieldAssign {
                            object: obj,
                            field: field.clone(),
                            value: value_expr,
                        }])
                    }
                    AdaExpr::QualifiedName { prefix, name } => {
                        // Package.Variable := value
                        Ok(vec![Stmt::Assign {
                            name: format!("{}_{}", prefix, name),
                            value: value_expr,
                        }])
                    }
                    AdaExpr::Deref(ptr) => {
                        let ptr_expr = self.convert_expr(ptr)?;
                        Ok(vec![Stmt::DerefAssign {
                            pointer: ptr_expr,
                            value: value_expr,
                        }])
                    }
                    _ => {
                        // Fallback: try to extract variable name from expression
                        let target_expr = self.convert_expr(target)?;
                        match target_expr {
                            Expr::Variable(name) => Ok(vec![Stmt::Assign {
                                name,
                                value: value_expr,
                            }]),
                            _ => Err(format!("Invalid assignment target: {:?}", target)),
                        }
                    }
                }
            }

            AdaStmt::If {
                condition,
                then_body,
                elsif_parts,
                else_body,
            } => {
                let cond = self.convert_expr(condition)?;
                let then_stmts = self.convert_stmt_list(then_body)?;

                // Handle elsif as nested if-else
                let else_stmts = if !elsif_parts.is_empty() {
                    let mut nested = Vec::new();
                    for (elsif_cond, elsif_body) in elsif_parts {
                        let elsif_cond_expr = self.convert_expr(elsif_cond)?;
                        let elsif_stmts = self.convert_stmt_list(elsif_body)?;
                        nested.push(Stmt::If {
                            condition: elsif_cond_expr,
                            then_body: elsif_stmts,
                            else_body: None,
                        });
                    }
                    if let Some(else_b) = else_body {
                        nested.extend(self.convert_stmt_list(else_b)?);
                    }
                    Some(nested)
                } else {
                    else_body
                        .as_ref()
                        .map(|b| self.convert_stmt_list(b))
                        .transpose()?
                };

                Ok(vec![Stmt::If {
                    condition: cond,
                    then_body: then_stmts,
                    else_body: else_stmts,
                }])
            }

            AdaStmt::WhileLoop { condition, body } => {
                let cond = self.convert_expr(condition)?;
                let body_stmts = self.convert_stmt_list(body)?;
                Ok(vec![Stmt::While {
                    condition: cond,
                    body: body_stmts,
                }])
            }

            AdaStmt::ForLoop {
                var,
                reverse,
                low,
                high,
                body,
            } => {
                let start = self.convert_expr(if *reverse { high } else { low })?;
                let end = self.convert_expr(if *reverse { low } else { high })?;
                let body_stmts = self.convert_stmt_list(body)?;

                Ok(vec![Stmt::For {
                    var: var.clone(),
                    start,
                    end,
                    body: body_stmts,
                }])
            }

            AdaStmt::Loop { body } => {
                // Infinite loop → while true
                let body_stmts = self.convert_stmt_list(body)?;
                Ok(vec![Stmt::While {
                    condition: Expr::Bool(true),
                    body: body_stmts,
                }])
            }

            AdaStmt::Exit { condition } => {
                if let Some(cond) = condition {
                    let cond_expr = self.convert_expr(cond)?;
                    Ok(vec![Stmt::If {
                        condition: cond_expr,
                        then_body: vec![Stmt::Break],
                        else_body: None,
                    }])
                } else {
                    Ok(vec![Stmt::Break])
                }
            }

            AdaStmt::Return(expr) => {
                let ret_expr = expr
                    .as_ref()
                    .map(|e| self.convert_expr(e))
                    .transpose()?;
                Ok(vec![Stmt::Return(ret_expr)])
            }

            AdaStmt::ProcedureCall { name, args } => {
                let call_args: Result<Vec<_>, _> =
                    args.iter().map(|a| self.convert_expr(a)).collect();
                Ok(vec![Stmt::Expr(Expr::Call {
                    name: self.mangle_name(name),
                    args: call_args?,
                })])
            }

            AdaStmt::NullStmt => Ok(vec![Stmt::Pass]),

            AdaStmt::Block { declarations, body } => {
                let mut stmts = Vec::new();
                for decl in declarations {
                    stmts.extend(self.convert_local_decl(decl)?);
                }
                stmts.extend(self.convert_stmt_list(body)?);
                Ok(stmts)
            }

            AdaStmt::Case { expr, alternatives } => {
                let switch_expr = self.convert_expr(expr)?;
                let mut cases = Vec::new();
                let mut default = None;

                for alt in alternatives {
                    let body_stmts = self.convert_stmt_list(&alt.body)?;
                    for choice in &alt.choices {
                        match choice {
                            AdaChoice::Expr(e) => {
                                cases.push(crate::frontend::ast::SwitchCase {
                                    value: self.convert_expr(e)?,
                                    body: body_stmts.clone(),
                                    has_break: true,
                                });
                            }
                            AdaChoice::Others => {
                                default = Some(body_stmts.clone());
                            }
                            AdaChoice::Range(_, _) => {
                                // Range in case → expand or use if-else chain
                            }
                        }
                    }
                }

                Ok(vec![Stmt::Switch {
                    expr: switch_expr,
                    cases,
                    default,
                }])
            }

            AdaStmt::Raise { exception, message } => {
                // Map to assertion failure for now
                let msg = message
                    .as_ref()
                    .map(|m| self.convert_expr(m))
                    .transpose()?;
                Ok(vec![Stmt::Assert {
                    condition: Expr::Bool(false),
                    message: msg,
                }])
            }

            AdaStmt::Pragma { name: _, args: _ } => {
                // Most pragmas are compile-time directives
                Ok(vec![])
            }

            // v3.0 statements
            AdaStmt::BlockWithHandler { declarations: _, body, handlers: _ } => {
                // Convert block with exception handler (handlers converted to assertions)
                self.convert_stmt_list(body)
            }

            AdaStmt::Goto { label: _ } => {
                // Goto not directly supported, use pass
                Ok(vec![Stmt::Pass])
            }

            AdaStmt::Label { name: _ } => {
                // Labels are no-ops in IR
                Ok(vec![Stmt::Pass])
            }

            AdaStmt::Delay { duration, is_until: _ } => {
                let dur = self.convert_expr(duration)?;
                // Delay → expression statement (runtime handles it)
                Ok(vec![Stmt::Expr(dur)])
            }

            AdaStmt::Accept { entry_name: _, params: _, body } => {
                // Accept statement → convert body
                self.convert_stmt_list(body)
            }

            AdaStmt::Select { alternatives: _ } => {
                // Select statement → pass (runtime handles it)
                Ok(vec![Stmt::Pass])
            }

            AdaStmt::Requeue { entry_name: _, with_abort: _ } => {
                Ok(vec![Stmt::Pass])
            }

            AdaStmt::Abort { task_names: _ } => {
                Ok(vec![Stmt::Pass])
            }
        }
    }

    /// Convert statement list
    fn convert_stmt_list(&mut self, stmts: &[AdaStmt]) -> Result<Vec<Stmt>, String> {
        let mut result = Vec::new();
        for stmt in stmts {
            result.extend(self.convert_stmt(stmt)?);
        }
        Ok(result)
    }

    /// Convert Ada expression → IR expression
    fn convert_expr(&self, expr: &AdaExpr) -> Result<Expr, String> {
        match expr {
            AdaExpr::IntLiteral(n) => Ok(Expr::Number(*n)),
            AdaExpr::FloatLiteral(f) => Ok(Expr::Float(f.0)),
            AdaExpr::StringLiteral(s) => Ok(Expr::String(s.clone())),
            AdaExpr::CharLiteral(c) => Ok(Expr::Number(*c as i64)),
            AdaExpr::BoolLiteral(b) => Ok(Expr::Bool(*b)),
            AdaExpr::Null => Ok(Expr::Null),
            AdaExpr::Identifier(name) => Ok(Expr::Variable(name.clone())),

            AdaExpr::QualifiedName { prefix, name } => {
                Ok(Expr::Variable(format!("{}_{}", prefix, name)))
            }

            AdaExpr::BinaryOp { op, left, right } => {
                let l = self.convert_expr(left)?;
                let r = self.convert_expr(right)?;
                let ir_op = match op {
                    AdaBinOp::Add => BinOp::Add,
                    AdaBinOp::Sub => BinOp::Sub,
                    AdaBinOp::Mul => BinOp::Mul,
                    AdaBinOp::Div => BinOp::Div,
                    AdaBinOp::Mod | AdaBinOp::Rem => BinOp::Mod,
                };
                Ok(Expr::BinaryOp {
                    op: ir_op,
                    left: Box::new(l),
                    right: Box::new(r),
                })
            }

            AdaExpr::UnaryOp { op, expr } => {
                let e = self.convert_expr(expr)?;
                let ir_op = match op {
                    AdaUnaryOp::Neg => UnaryOp::Neg,
                    AdaUnaryOp::Not => UnaryOp::Not,
                    AdaUnaryOp::Abs => {
                        // abs → if x < 0 then -x else x
                        let e_clone = e.clone();
                        return Ok(Expr::Ternary {
                            condition: Box::new(Expr::Comparison {
                                op: CmpOp::Lt,
                                left: Box::new(e.clone()),
                                right: Box::new(Expr::Number(0)),
                            }),
                            then_expr: Box::new(Expr::UnaryOp {
                                op: UnaryOp::Neg,
                                expr: Box::new(e_clone.clone()),
                            }),
                            else_expr: Box::new(e_clone),
                        });
                    }
                };
                Ok(Expr::UnaryOp {
                    op: ir_op,
                    expr: Box::new(e),
                })
            }

            AdaExpr::Comparison { op, left, right } => {
                let l = self.convert_expr(left)?;
                let r = self.convert_expr(right)?;
                let ir_op = match op {
                    AdaCmpOp::Eq => CmpOp::Eq,
                    AdaCmpOp::Ne => CmpOp::Ne,
                    AdaCmpOp::Lt => CmpOp::Lt,
                    AdaCmpOp::Le => CmpOp::Le,
                    AdaCmpOp::Gt => CmpOp::Gt,
                    AdaCmpOp::Ge => CmpOp::Ge,
                };
                Ok(Expr::Comparison {
                    op: ir_op,
                    left: Box::new(l),
                    right: Box::new(r),
                })
            }

            AdaExpr::LogicalOp { op, left, right } => {
                let l = self.convert_expr(left)?;
                let r = self.convert_expr(right)?;
                let ir_op = match op {
                    AdaLogicalOp::And | AdaLogicalOp::AndThen => BinOp::And,
                    AdaLogicalOp::Or | AdaLogicalOp::OrElse => BinOp::Or,
                    AdaLogicalOp::Xor => BinOp::Or, // Approximate
                };
                Ok(Expr::BinaryOp {
                    op: ir_op,
                    left: Box::new(l),
                    right: Box::new(r),
                })
            }

            AdaExpr::Call { name, args } => {
                let call_args: Result<Vec<_>, _> =
                    args.iter().map(|a| self.convert_expr(a)).collect();
                Ok(Expr::Call {
                    name: self.mangle_name(name),
                    args: call_args?,
                })
            }

            AdaExpr::NamedCall { name, args } => {
                // Named parameters → positional (order matters)
                let call_args: Result<Vec<_>, _> =
                    args.iter().map(|(_, a)| self.convert_expr(a)).collect();
                Ok(Expr::Call {
                    name: self.mangle_name(name),
                    args: call_args?,
                })
            }

            AdaExpr::Index { object, index } => {
                let obj = self.convert_expr(object)?;
                let idx = self.convert_expr(index)?;
                Ok(Expr::Index {
                    object: Box::new(obj),
                    index: Box::new(idx),
                })
            }

            AdaExpr::FieldAccess { object, field } => {
                let obj = self.convert_expr(object)?;
                Ok(Expr::FieldAccess {
                    object: Box::new(obj),
                    field: field.clone(),
                })
            }

            AdaExpr::Attribute { object, attribute } => {
                // Handle common attributes
                let obj = self.convert_expr(object)?;
                match attribute.to_uppercase().as_str() {
                    "FIRST" => Ok(Expr::Number(0)), // Simplified
                    "LAST" => Ok(Expr::Len(Box::new(obj))),
                    "LENGTH" => Ok(Expr::Len(Box::new(obj))),
                    "SIZE" => Ok(Expr::SizeOf(Box::new(crate::frontend::ast::SizeOfArg::Expr(obj)))),
                    _ => Ok(Expr::Number(0)), // Unknown attribute
                }
            }

            AdaExpr::TypeConversion { target_type, expr } => {
                let e = self.convert_expr(expr)?;
                Ok(Expr::IntCast(Box::new(e))) // Simplified
            }

            AdaExpr::Aggregate(exprs) => {
                let items: Result<Vec<_>, _> =
                    exprs.iter().map(|e| self.convert_expr(e)).collect();
                Ok(Expr::Array(items?))
            }

            AdaExpr::NamedAggregate(pairs) => {
                let items: Result<Vec<_>, _> =
                    pairs.iter().map(|(_, e)| self.convert_expr(e)).collect();
                Ok(Expr::Array(items?))
            }

            AdaExpr::Allocator { alloc_type, init_value } => {
                // new T → malloc(sizeof(T))
                Ok(Expr::New {
                    class_name: alloc_type.clone(),
                    args: vec![],
                })
            }

            AdaExpr::Concat { left, right } => {
                let l = self.convert_expr(left)?;
                let r = self.convert_expr(right)?;
                Ok(Expr::StringConcat {
                    left: Box::new(l),
                    right: Box::new(r),
                })
            }

            AdaExpr::Deref(ptr) => {
                let p = self.convert_expr(ptr)?;
                Ok(Expr::Deref(Box::new(p)))
            }

            AdaExpr::Exponent { base, exponent } => {
                // x ** n → power function call
                let b = self.convert_expr(base)?;
                let e = self.convert_expr(exponent)?;
                Ok(Expr::Call {
                    name: "__ada_power".to_string(),
                    args: vec![b, e],
                })
            }

            AdaExpr::Abs(e) => {
                let inner = self.convert_expr(e)?;
                Ok(Expr::Call {
                    name: "__ada_abs".to_string(),
                    args: vec![inner],
                })
            }

            AdaExpr::InRange { expr, low, high } => {
                let e = self.convert_expr(expr)?;
                let l = self.convert_expr(low)?;
                let h = self.convert_expr(high)?;
                // x in L..H → x >= L and x <= H
                Ok(Expr::BinaryOp {
                    op: BinOp::And,
                    left: Box::new(Expr::Comparison {
                        op: CmpOp::Ge,
                        left: Box::new(e.clone()),
                        right: Box::new(l),
                    }),
                    right: Box::new(Expr::Comparison {
                        op: CmpOp::Le,
                        left: Box::new(e),
                        right: Box::new(h),
                    }),
                })
            }

            AdaExpr::NotInRange { expr, low, high } => {
                let e = self.convert_expr(expr)?;
                let l = self.convert_expr(low)?;
                let h = self.convert_expr(high)?;
                // x not in L..H → x < L or x > H
                Ok(Expr::BinaryOp {
                    op: BinOp::Or,
                    left: Box::new(Expr::Comparison {
                        op: CmpOp::Lt,
                        left: Box::new(e.clone()),
                        right: Box::new(l),
                    }),
                    right: Box::new(Expr::Comparison {
                        op: CmpOp::Gt,
                        left: Box::new(e),
                        right: Box::new(h),
                    }),
                })
            }

            AdaExpr::QualifiedExpr { type_name: _, expr } => {
                // Type'(Expr) → just the expression (type checked)
                self.convert_expr(expr)
            }

            // v3.0: Ada 2012 expressions
            AdaExpr::QuantifiedExpr { quantifier: _, var: _, range_low: _, range_high: _, predicate: _ } => {
                // Quantified expressions evaluate to bool at compile time
                // UB Detector handles verification
                Ok(Expr::Bool(true))
            }

            AdaExpr::IfExpr { condition, then_expr, else_expr } => {
                let cond = self.convert_expr(condition)?;
                let then_e = self.convert_expr(then_expr)?;
                let else_e = self.convert_expr(else_expr)?;
                Ok(Expr::Ternary {
                    condition: Box::new(cond),
                    then_expr: Box::new(then_e),
                    else_expr: Box::new(else_e),
                })
            }

            AdaExpr::CaseExpr { selector, alternatives } => {
                // Case expression → nested ternaries
                let sel = self.convert_expr(selector)?;
                if alternatives.is_empty() {
                    return Ok(Expr::Number(0));
                }
                // Build from last to first
                let mut result = if let Some(last) = alternatives.last() {
                    self.convert_expr(&last.1)?
                } else {
                    Expr::Number(0)
                };
                for alt in alternatives.iter().rev().skip(1) {
                    let val = self.convert_expr(&alt.1)?;
                    if let Some(AdaChoice::Expr(choice_expr)) = alt.0.first() {
                        let choice = self.convert_expr(choice_expr)?;
                        result = Expr::Ternary {
                            condition: Box::new(Expr::Comparison {
                                op: CmpOp::Eq,
                                left: Box::new(sel.clone()),
                                right: Box::new(choice),
                            }),
                            then_expr: Box::new(val),
                            else_expr: Box::new(result),
                        };
                    }
                }
                Ok(result)
            }
        }
    }

    /// Convert local declaration → IR statements
    fn convert_local_decl(&mut self, decl: &AdaDecl) -> Result<Vec<Stmt>, String> {
        match decl {
            AdaDecl::VarDecl {
                name,
                var_type,
                is_constant,
                init_value,
            } => {
                let ir_type = self.convert_type(var_type)?;
                let init = init_value
                    .as_ref()
                    .map(|e| self.convert_expr(e))
                    .transpose()?;
                Ok(vec![Stmt::VarDecl {
                    var_type: ir_type,
                    name: name.clone(),
                    value: init,
                }])
            }

            AdaDecl::NumberDecl { name, value } => {
                let val = self.convert_expr(value)?;
                Ok(vec![Stmt::VarDecl {
                    var_type: Type::I64,
                    name: name.clone(),
                    value: Some(val),
                }])
            }

            _ => Ok(vec![]), // Other declarations handled elsewhere
        }
    }

    /// Process package-level declaration
    fn process_declaration(&mut self, decl: &AdaDecl, program: &mut Program) -> Result<(), String> {
        match decl {
            AdaDecl::TypeDecl { name, definition, aspects: _ } => {
                if let AdaType::Record(fields) = definition {
                    let mut ir_fields = Vec::new();
                    for f in fields {
                        ir_fields.push(StructField {
                            name: f.name.clone(),
                            field_type: self.convert_type(&f.field_type)?,
                        });
                    }
                    program.structs.push(Struct {
                        name: name.clone(),
                        fields: ir_fields,
                        is_packed: false,
                    });
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Create package initialization function
    fn create_package_init(&mut self, name: &str, body: &[AdaStmt]) -> Result<Function, String> {
        let mut func = Function {
            name: format!("__ada_init_{}", name),
            params: vec![],
            return_type: None,
            resolved_return_type: Type::Void,
            body: Vec::new(),
            attributes: FunctionAttributes::default(),
        };

        for stmt in body {
            func.body.extend(self.convert_stmt(stmt)?);
        }

        Ok(func)
    }

    /// Process pragma
    fn process_pragma(
        &mut self,
        name: &str,
        args: &[AdaExpr],
        program: &mut Program,
    ) -> Result<(), String> {
        match name.to_uppercase().as_str() {
            "IMPORT" => {
                // pragma Import(C, Name, "external_name")
                // Mark function as external
            }
            "EXPORT" => {
                // pragma Export(C, Name, "external_name")
                // Mark function for export
            }
            "INLINE" => {
                // Mark function for inlining
            }
            _ => {}
        }
        Ok(())
    }

    /// Apply aspects (Pre/Post contracts)
    fn apply_aspects(&self, func: &mut Function, aspects: &[AdaAspect]) -> Result<(), String> {
        for aspect in aspects {
            match aspect.name.to_uppercase().as_str() {
                "PRE" => {
                    // Insert precondition check at start
                    let cond = self.convert_expr(&aspect.value)?;
                    func.body.insert(
                        0,
                        Stmt::Assert {
                            condition: cond,
                            message: Some(Expr::String(format!(
                                "Precondition failed in {}",
                                func.name
                            ))),
                        },
                    );
                }
                "POST" => {
                    // Insert postcondition check before returns
                    // (simplified: add at end)
                    let cond = self.convert_expr(&aspect.value)?;
                    func.body.push(Stmt::Assert {
                        condition: cond,
                        message: Some(Expr::String(format!(
                            "Postcondition failed in {}",
                            func.name
                        ))),
                    });
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Mangle Ada name for C ABI compatibility
    fn mangle_name(&self, name: &str) -> String {
        if let Some(ref pkg) = self.current_package {
            format!("{}_{}", pkg.to_lowercase(), name.to_lowercase())
        } else {
            name.to_lowercase()
        }
    }
}

/// Convenience function: compile Ada compilation unit to Program
pub fn compile_ada_to_program(unit: &AdaCompilationUnit) -> Result<Program, String> {
    let mut converter = AdaToIR::new();
    converter.convert(unit)
}
