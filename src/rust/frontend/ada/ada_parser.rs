// ============================================================
// Ada Parser for UADead-BIB
// ============================================================
// Recursive descent parser: AdaToken stream → Ada AST
// Supports: procedures, functions, packages, records,
//           range types, contracts (Pre/Post), pragma Import
// ============================================================

use super::ada_ast::*;
use super::ada_lexer::AdaToken;

pub struct AdaParser {
    tokens: Vec<AdaToken>,
    lines: Vec<usize>,
    pos: usize,
}

impl AdaParser {
    pub fn new(tokens: Vec<AdaToken>, lines: Vec<usize>) -> Self {
        Self {
            tokens,
            lines,
            pos: 0,
        }
    }

    // ========== Token helpers ==========

    fn current(&self) -> &AdaToken {
        self.tokens.get(self.pos).unwrap_or(&AdaToken::Eof)
    }

    fn peek(&self) -> &AdaToken {
        self.tokens.get(self.pos + 1).unwrap_or(&AdaToken::Eof)
    }

    #[allow(dead_code)]
    fn current_line(&self) -> usize {
        self.lines.get(self.pos).copied().unwrap_or(0)
    }

    fn advance(&mut self) -> AdaToken {
        let tok = self.current().clone();
        self.pos += 1;
        tok
    }

    fn expect(&mut self, expected: &AdaToken) -> Result<(), String> {
        if self.current() == expected {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {:?}, got {:?} at token position {}",
                expected,
                self.current(),
                self.pos
            ))
        }
    }

    fn eat(&mut self, expected: &AdaToken) -> bool {
        if self.current() == expected {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_identifier(&mut self) -> Result<String, String> {
        match self.current().clone() {
            AdaToken::Identifier(name) => {
                self.advance();
                Ok(name)
            }
            other => Err(format!("Expected identifier, got {:?}", other)),
        }
    }

    fn expect_semicolon(&mut self) -> Result<(), String> {
        self.expect(&AdaToken::Semicolon)
    }

    // ========== Top-level parsing ==========

    pub fn parse_compilation_unit(&mut self) -> Result<AdaCompilationUnit, String> {
        let mut unit = AdaCompilationUnit::new();

        // Parse context clauses (with/use at top)
        while matches!(self.current(), AdaToken::With | AdaToken::Use) {
            let clause = self.parse_context_clause()?;
            unit.context_clauses.push(clause);
        }

        // Parse compilation unit items
        while *self.current() != AdaToken::Eof {
            let item = self.parse_top_level()?;
            unit.unit.push(item);
        }

        Ok(unit)
    }

    fn parse_context_clause(&mut self) -> Result<AdaTopLevel, String> {
        match self.current() {
            AdaToken::With => {
                self.advance();
                let name = self.parse_dotted_name()?;
                self.expect_semicolon()?;
                Ok(AdaTopLevel::WithClause { package: name })
            }
            AdaToken::Use => {
                self.advance();
                let name = self.parse_dotted_name()?;
                self.expect_semicolon()?;
                Ok(AdaTopLevel::UseClause { package: name })
            }
            other => Err(format!("Expected with/use, got {:?}", other)),
        }
    }

    fn parse_dotted_name(&mut self) -> Result<String, String> {
        let mut name = self.expect_identifier()?;
        while self.eat(&AdaToken::Dot) {
            let part = self.expect_identifier()?;
            name.push('.');
            name.push_str(&part);
        }
        Ok(name)
    }

    fn parse_top_level(&mut self) -> Result<AdaTopLevel, String> {
        match self.current().clone() {
            AdaToken::Procedure => self.parse_procedure_def(),
            AdaToken::Function => self.parse_function_def(),
            AdaToken::Package => self.parse_package(),
            AdaToken::Pragma => self.parse_pragma_top(),
            AdaToken::Generic => self.parse_generic(),
            AdaToken::Task => self.parse_task(),
            AdaToken::Protected => self.parse_protected(),
            AdaToken::With => {
                let clause = self.parse_context_clause()?;
                Ok(clause)
            }
            AdaToken::Use => {
                let clause = self.parse_context_clause()?;
                Ok(clause)
            }
            AdaToken::For => self.parse_representation_clause_top(),
            other => Err(format!("Unexpected top-level token: {:?}", other)),
        }
    }

    // ========== Procedure ==========

    fn parse_procedure_def(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Procedure)?;
        let name = self.expect_identifier()?;

        let params = if self.eat(&AdaToken::LParen) {
            let p = self.parse_param_list()?;
            self.expect(&AdaToken::RParen)?;
            p
        } else {
            Vec::new()
        };

        let aspects = self.parse_aspects()?;

        self.expect(&AdaToken::Is)?;

        let declarations = self.parse_declarations()?;

        self.expect(&AdaToken::Begin)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;

        // Optional ending name
        if let AdaToken::Identifier(_) = self.current() {
            self.advance();
        }
        self.expect_semicolon()?;

        Ok(AdaTopLevel::ProcedureDef {
            name,
            params,
            declarations,
            body,
            aspects,
        })
    }

    // ========== Function ==========

    fn parse_function_def(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Function)?;
        let name = self.expect_identifier()?;

        let params = if self.eat(&AdaToken::LParen) {
            let p = self.parse_param_list()?;
            self.expect(&AdaToken::RParen)?;
            p
        } else {
            Vec::new()
        };

        self.expect(&AdaToken::Return)?;
        let return_type = self.parse_type_ref()?;

        let aspects = self.parse_aspects()?;

        self.expect(&AdaToken::Is)?;

        let declarations = self.parse_declarations()?;

        self.expect(&AdaToken::Begin)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;

        // Optional ending name
        if let AdaToken::Identifier(_) = self.current() {
            self.advance();
        }
        self.expect_semicolon()?;

        Ok(AdaTopLevel::FunctionDef {
            name,
            params,
            return_type,
            declarations,
            body,
            aspects,
        })
    }

    // ========== Package ==========

    fn parse_package(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Package)?;

        if self.eat(&AdaToken::Body) {
            let name = self.parse_dotted_name()?;
            self.expect(&AdaToken::Is)?;
            let declarations = self.parse_declarations()?;

            let body = if self.eat(&AdaToken::Begin) {
                let stmts = self.parse_stmt_list()?;
                Some(stmts)
            } else {
                None
            };

            self.expect(&AdaToken::End)?;
            // Optional ending name
            if let AdaToken::Identifier(_) = self.current() {
                self.parse_dotted_name()?;
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::PackageBody {
                name,
                declarations,
                body,
            })
        } else {
            let name = self.parse_dotted_name()?;
            self.expect(&AdaToken::Is)?;

            let mut declarations = Vec::new();
            let mut private_decls = Vec::new();
            let mut in_private = false;

            while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                if self.eat(&AdaToken::Private) {
                    in_private = true;
                    continue;
                }
                let decl = self.parse_declaration()?;
                if in_private {
                    private_decls.push(decl);
                } else {
                    declarations.push(decl);
                }
            }

            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.parse_dotted_name()?;
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::PackageSpec {
                name,
                declarations,
                private_decls,
            })
        }
    }

    // ========== Pragma ==========

    fn parse_pragma_top(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Pragma)?;
        let name = self.expect_identifier()?;
        let args = if self.eat(&AdaToken::LParen) {
            let a = self.parse_expr_list()?;
            self.expect(&AdaToken::RParen)?;
            a
        } else {
            Vec::new()
        };
        self.expect_semicolon()?;

        Ok(AdaTopLevel::Pragma { name, args })
    }

    // ========== Parameter list ==========

    fn parse_param_list(&mut self) -> Result<Vec<AdaParam>, String> {
        let mut params = Vec::new();
        if matches!(self.current(), AdaToken::RParen) {
            return Ok(params);
        }

        loop {
            let mut names = vec![self.expect_identifier()?];
            while self.eat(&AdaToken::Comma) {
                names.push(self.expect_identifier()?);
            }

            self.expect(&AdaToken::Colon)?;

            let mode = self.parse_param_mode();
            let param_type = self.parse_type_ref()?;

            let default_value = if self.eat(&AdaToken::Assign) {
                Some(self.parse_expression()?)
            } else {
                None
            };

            for name in names {
                params.push(AdaParam {
                    name,
                    mode,
                    param_type: param_type.clone(),
                    default_value: default_value.clone(),
                });
            }

            if !self.eat(&AdaToken::Semicolon) {
                break;
            }
            if matches!(self.current(), AdaToken::RParen) {
                break;
            }
        }

        Ok(params)
    }

    fn parse_param_mode(&mut self) -> AdaParamMode {
        if self.eat(&AdaToken::In) {
            if self.eat(&AdaToken::Out) {
                AdaParamMode::InOut
            } else {
                AdaParamMode::In
            }
        } else if self.eat(&AdaToken::Out) {
            AdaParamMode::Out
        } else {
            AdaParamMode::In
        }
    }

    // ========== Type references ==========

    fn parse_type_ref(&mut self) -> Result<AdaType, String> {
        if self.eat(&AdaToken::Access) {
            let inner = self.parse_type_ref()?;
            return Ok(AdaType::Access(Box::new(inner)));
        }

        let name = self.parse_dotted_name()?;
        match name.as_str() {
            "Integer" => Ok(AdaType::Integer),
            "Natural" => Ok(AdaType::Natural),
            "Positive" => Ok(AdaType::Positive),
            "Float" => Ok(AdaType::Float),
            "Long_Float" => Ok(AdaType::Long_Float),
            "Boolean" => Ok(AdaType::Boolean),
            "Character" => Ok(AdaType::Character),
            "String" => Ok(AdaType::String),
            "Integer_8" => Ok(AdaType::Integer_8),
            "Integer_16" => Ok(AdaType::Integer_16),
            "Integer_32" => Ok(AdaType::Integer_32),
            "Integer_64" => Ok(AdaType::Integer_64),
            "Unsigned_8" => Ok(AdaType::Unsigned_8),
            "Unsigned_16" => Ok(AdaType::Unsigned_16),
            "Unsigned_32" => Ok(AdaType::Unsigned_32),
            "Unsigned_64" => Ok(AdaType::Unsigned_64),
            _ => {
                if name.contains('.') {
                    let parts: Vec<&str> = name.rsplitn(2, '.').collect();
                    Ok(AdaType::Qualified {
                        package: parts[1].to_string(),
                        name: parts[0].to_string(),
                    })
                } else {
                    Ok(AdaType::Named(name))
                }
            }
        }
    }

    // ========== Type definitions ==========

    fn parse_type_definition(&mut self) -> Result<AdaType, String> {
        match self.current().clone() {
            AdaToken::Range => {
                self.advance();
                let low = self.parse_expression()?;
                self.expect(&AdaToken::DoubleDot)?;
                let high = self.parse_expression()?;
                Ok(AdaType::Range {
                    base: Box::new(AdaType::Integer),
                    low: Box::new(low),
                    high: Box::new(high),
                })
            }
            AdaToken::Mod => {
                self.advance();
                let modulus = self.parse_expression()?;
                Ok(AdaType::Modular(Box::new(modulus)))
            }
            AdaToken::Digits => {
                self.advance();
                let digits = self.parse_expression()?;
                let range = if self.eat(&AdaToken::Range) {
                    let low = self.parse_expression()?;
                    self.expect(&AdaToken::DoubleDot)?;
                    let high = self.parse_expression()?;
                    Some((Box::new(low), Box::new(high)))
                } else {
                    None
                };
                Ok(AdaType::DigitsType {
                    digits: Box::new(digits),
                    range,
                })
            }
            AdaToken::Delta => {
                self.advance();
                let delta = self.parse_expression()?;
                let range = if self.eat(&AdaToken::Range) {
                    let low = self.parse_expression()?;
                    self.expect(&AdaToken::DoubleDot)?;
                    let high = self.parse_expression()?;
                    Some((Box::new(low), Box::new(high)))
                } else {
                    None
                };
                Ok(AdaType::DeltaType {
                    delta: Box::new(delta),
                    range,
                })
            }
            AdaToken::Record => {
                self.advance();
                let fields = self.parse_record_fields()?;
                self.expect(&AdaToken::End)?;
                self.expect(&AdaToken::Record)?;
                Ok(AdaType::Record(fields))
            }
            AdaToken::Tagged => {
                self.advance();
                self.expect(&AdaToken::Record)?;
                let fields = self.parse_record_fields()?;
                self.expect(&AdaToken::End)?;
                self.expect(&AdaToken::Record)?;
                Ok(AdaType::TaggedRecord {
                    parent: None,
                    fields,
                })
            }
            AdaToken::New => {
                self.advance();
                let parent_name = self.parse_dotted_name()?;
                if self.eat(&AdaToken::With) {
                    if self.eat(&AdaToken::Record) {
                        let fields = self.parse_record_fields()?;
                        self.expect(&AdaToken::End)?;
                        self.expect(&AdaToken::Record)?;
                        Ok(AdaType::TaggedRecord {
                            parent: Some(Box::new(AdaType::Named(parent_name))),
                            fields,
                        })
                    } else {
                        // new T with null record
                        self.expect(&AdaToken::Null)?;
                        self.expect(&AdaToken::Record)?;
                        Ok(AdaType::TaggedRecord {
                            parent: Some(Box::new(AdaType::Named(parent_name))),
                            fields: Vec::new(),
                        })
                    }
                } else {
                    Ok(AdaType::Named(parent_name))
                }
            }
            AdaToken::Array => {
                self.advance();
                self.expect(&AdaToken::LParen)?;
                
                // Parse index types (can be multiple for multidimensional)
                let mut index_types = Vec::new();
                let mut is_unconstrained = false;
                
                loop {
                    let idx_type = self.parse_array_index_spec()?;
                    index_types.push(idx_type.0);
                    is_unconstrained = is_unconstrained || idx_type.1;
                    
                    if !self.eat(&AdaToken::Comma) {
                        break;
                    }
                }
                
                self.expect(&AdaToken::RParen)?;
                self.expect(&AdaToken::Of)?;
                let element_type = self.parse_type_ref()?;
                
                // For multidimensional, nest the array types
                if index_types.len() == 1 {
                    if is_unconstrained {
                        Ok(AdaType::UnconstrainedArray {
                            index_type: Box::new(index_types.remove(0)),
                            element_type: Box::new(element_type),
                        })
                    } else {
                        Ok(AdaType::Array {
                            index_type: Box::new(index_types.remove(0)),
                            element_type: Box::new(element_type),
                        })
                    }
                } else {
                    // Multidimensional array
                    Ok(AdaType::MultiDimArray {
                        index_types,
                        element_type: Box::new(element_type),
                        is_unconstrained,
                    })
                }
            }
            AdaToken::Access => {
                self.advance();
                let target = self.parse_type_ref()?;
                Ok(AdaType::Access(Box::new(target)))
            }
            AdaToken::LParen => {
                // Enumeration type: (Val1, Val2, ...)
                self.advance();
                let mut _values = vec![self.expect_identifier()?];
                while self.eat(&AdaToken::Comma) {
                    _values.push(self.expect_identifier()?);
                }
                self.expect(&AdaToken::RParen)?;
                // For now, map enumeration to Integer
                Ok(AdaType::Integer)
            }
            _ => {
                // Named type reference (subtype of existing)
                let name = self.parse_dotted_name()?;
                if self.eat(&AdaToken::Range) {
                    let low = self.parse_expression()?;
                    self.expect(&AdaToken::DoubleDot)?;
                    let high = self.parse_expression()?;
                    Ok(AdaType::Range {
                        base: Box::new(AdaType::Named(name)),
                        low: Box::new(low),
                        high: Box::new(high),
                    })
                } else {
                    Ok(AdaType::Named(name))
                }
            }
        }
    }

    fn parse_record_fields(&mut self) -> Result<Vec<AdaRecordField>, String> {
        let mut fields = Vec::new();
        while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
            if matches!(self.current(), AdaToken::Null) {
                self.advance();
                self.expect_semicolon()?;
                continue;
            }
            let mut names = vec![self.expect_identifier()?];
            while self.eat(&AdaToken::Comma) {
                names.push(self.expect_identifier()?);
            }
            self.expect(&AdaToken::Colon)?;
            let field_type = self.parse_type_ref()?;
            let default_value = if self.eat(&AdaToken::Assign) {
                Some(self.parse_expression()?)
            } else {
                None
            };
            self.expect_semicolon()?;

            for name in names {
                fields.push(AdaRecordField {
                    name,
                    field_type: field_type.clone(),
                    default_value: default_value.clone(),
                });
            }
        }
        Ok(fields)
    }

    // ========== Array index spec ==========

    /// Parse array index specification, returns (type, is_unconstrained)
    fn parse_array_index_spec(&mut self) -> Result<(AdaType, bool), String> {
        // Could be:
        // - Type_Name range <>  (unconstrained)
        // - Type_Name           (constrained by type)
        // - Low .. High         (anonymous range)
        
        // Check for range expression first: expr .. expr
        if let Ok(low) = self.parse_expression() {
            if self.eat(&AdaToken::DoubleDot) {
                let high = self.parse_expression()?;
                return Ok((AdaType::Range {
                    base: Box::new(AdaType::Integer),
                    low: Box::new(low),
                    high: Box::new(high),
                }, false));
            }
            // It was just a type name parsed as expression
            if let AdaExpr::Identifier(name) = low {
                if self.eat(&AdaToken::Range) {
                    self.expect(&AdaToken::BoxOp)?;
                    return Ok((AdaType::Named(name), true));
                }
                return Ok((AdaType::Named(name), false));
            }
        }
        
        // Fallback: parse as type reference
        let type_ref = self.parse_type_ref()?;
        let is_unconstrained = self.eat(&AdaToken::Range) && self.eat(&AdaToken::BoxOp);
        Ok((type_ref, is_unconstrained))
    }

    // ========== Aspects (Ada 2012) ==========

    fn parse_aspects(&mut self) -> Result<Vec<AdaAspect>, String> {
        let mut aspects = Vec::new();
        if !self.eat(&AdaToken::With) {
            return Ok(aspects);
        }

        loop {
            let name = match self.current().clone() {
                AdaToken::Pre => { self.advance(); "Pre".to_string() }
                AdaToken::Post => { self.advance(); "Post".to_string() }
                AdaToken::Invariant => { self.advance(); "Invariant".to_string() }
                AdaToken::Contract => { self.advance(); "Contract".to_string() }
                AdaToken::Identifier(n) => { self.advance(); n }
                _ => break,
            };

            // Some aspects are boolean (no => value), like Export, Inline, Pure
            if self.eat(&AdaToken::Arrow) {
                let value = self.parse_expression()?;
                aspects.push(AdaAspect { name, value });
            } else {
                // Boolean aspect: Export, Inline, Atomic, Volatile, etc.
                aspects.push(AdaAspect { 
                    name, 
                    value: AdaExpr::BoolLiteral(true),
                });
            }

            if !self.eat(&AdaToken::Comma) {
                break;
            }
        }

        Ok(aspects)
    }

    // ========== Declarations ==========

    fn parse_declarations(&mut self) -> Result<Vec<AdaDecl>, String> {
        let mut decls = Vec::new();
        while !matches!(
            self.current(),
            AdaToken::Begin | AdaToken::End | AdaToken::Eof
        ) {
            let decl = self.parse_declaration()?;
            decls.push(decl);
        }
        Ok(decls)
    }

    fn parse_declaration(&mut self) -> Result<AdaDecl, String> {
        match self.current().clone() {
            AdaToken::Identifier(_) => self.parse_var_or_number_decl(),
            AdaToken::Type => self.parse_type_decl(),
            AdaToken::Subtype => self.parse_subtype_decl(),
            AdaToken::Use => {
                self.advance();
                let package = self.parse_dotted_name()?;
                self.expect_semicolon()?;
                Ok(AdaDecl::UseClause { package })
            }
            AdaToken::Pragma => {
                self.advance();
                let name = self.expect_identifier()?;
                let args = if self.eat(&AdaToken::LParen) {
                    let a = self.parse_expr_list()?;
                    self.expect(&AdaToken::RParen)?;
                    a
                } else {
                    Vec::new()
                };
                self.expect_semicolon()?;
                Ok(AdaDecl::PragmaDecl { name, args })
            }
            AdaToken::Procedure => {
                self.advance();
                let name = self.expect_identifier()?;
                let params = if self.eat(&AdaToken::LParen) {
                    let p = self.parse_param_list()?;
                    self.expect(&AdaToken::RParen)?;
                    p
                } else {
                    Vec::new()
                };
                self.expect_semicolon()?;
                Ok(AdaDecl::SubprogramDecl {
                    name,
                    params,
                    return_type: None,
                })
            }
            AdaToken::Function => {
                self.advance();
                let name = self.expect_identifier()?;
                let params = if self.eat(&AdaToken::LParen) {
                    let p = self.parse_param_list()?;
                    self.expect(&AdaToken::RParen)?;
                    p
                } else {
                    Vec::new()
                };
                self.expect(&AdaToken::Return)?;
                let ret_type = self.parse_type_ref()?;
                self.expect_semicolon()?;
                Ok(AdaDecl::SubprogramDecl {
                    name,
                    params,
                    return_type: Some(ret_type),
                })
            }
            AdaToken::Entry => {
                self.parse_entry_decl()
            }
            AdaToken::For => {
                // Representation clause inside declarations
                self.advance();
                let target = self.parse_dotted_name()?;
                if self.eat(&AdaToken::Apostrophe) {
                    let attribute = self.expect_identifier()?;
                    self.expect(&AdaToken::Use)?;
                    let value = self.parse_expression()?;
                    self.expect_semicolon()?;
                    Ok(AdaDecl::RepresentationClause { target, attribute, value })
                } else if self.eat(&AdaToken::Use) {
                    if self.eat(&AdaToken::Record) {
                        // Record representation clause - skip fields
                        while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                            self.advance();
                        }
                        self.expect(&AdaToken::End)?;
                        self.expect(&AdaToken::Record)?;
                        self.expect_semicolon()?;
                        Ok(AdaDecl::RecordRepClause { target, fields: Vec::new() })
                    } else {
                        let value = self.parse_expression()?;
                        self.expect_semicolon()?;
                        Ok(AdaDecl::RepresentationClause {
                            target,
                            attribute: "Value".to_string(),
                            value,
                        })
                    }
                } else {
                    Err(format!("Expected ' or use after for {}", target))
                }
            }
            other => Err(format!("Unexpected declaration token: {:?}", other)),
        }
    }

    fn parse_var_or_number_decl(&mut self) -> Result<AdaDecl, String> {
        let name = self.expect_identifier()?;
        self.expect(&AdaToken::Colon)?;

        // Check for exception declaration: E : exception;
        if self.eat(&AdaToken::Exception) {
            self.expect_semicolon()?;
            return Ok(AdaDecl::ExceptionDecl { name });
        }

        let is_constant = self.eat(&AdaToken::Constant);

        // Check for number declaration: N : constant := expr
        if is_constant && self.eat(&AdaToken::Assign) {
            let value = self.parse_expression()?;
            self.expect_semicolon()?;
            return Ok(AdaDecl::NumberDecl { name, value });
        }

        let var_type = self.parse_type_ref()?;

        // Check for renames
        if self.eat(&AdaToken::Renames) {
            let renamed = self.parse_dotted_name()?;
            self.expect_semicolon()?;
            return Ok(AdaDecl::RenameDecl { name, renamed });
        }

        let init_value = if self.eat(&AdaToken::Assign) {
            Some(self.parse_expression()?)
        } else {
            None
        };
        self.expect_semicolon()?;

        Ok(AdaDecl::VarDecl {
            name,
            var_type,
            is_constant,
            init_value,
        })
    }

    fn parse_type_decl(&mut self) -> Result<AdaDecl, String> {
        self.expect(&AdaToken::Type)?;
        let name = self.expect_identifier()?;
        self.expect(&AdaToken::Is)?;
        let definition = self.parse_type_definition()?;
        
        // Parse optional aspects: with Type_Invariant => ..., ...
        let aspects = if self.eat(&AdaToken::With) {
            self.parse_aspects()?
        } else {
            Vec::new()
        };
        
        self.expect_semicolon()?;

        Ok(AdaDecl::TypeDecl { name, definition, aspects })
    }

    fn parse_subtype_decl(&mut self) -> Result<AdaDecl, String> {
        self.expect(&AdaToken::Subtype)?;
        let name = self.expect_identifier()?;
        self.expect(&AdaToken::Is)?;
        let base_type = self.parse_type_definition()?;
        self.expect_semicolon()?;

        Ok(AdaDecl::SubtypeDecl { name, base_type })
    }

    // ========== Statements ==========

    fn parse_stmt_list(&mut self) -> Result<Vec<AdaStmt>, String> {
        let mut stmts = Vec::new();
        while !matches!(
            self.current(),
            AdaToken::End | AdaToken::Elsif | AdaToken::Else
                | AdaToken::When | AdaToken::Exception | AdaToken::Eof
        ) {
            let stmt = self.parse_statement()?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    fn parse_statement(&mut self) -> Result<AdaStmt, String> {
        match self.current().clone() {
            AdaToken::Null => {
                self.advance();
                self.expect_semicolon()?;
                Ok(AdaStmt::NullStmt)
            }
            AdaToken::Return => {
                self.advance();
                let value = if matches!(self.current(), AdaToken::Semicolon) {
                    None
                } else {
                    Some(self.parse_expression()?)
                };
                self.expect_semicolon()?;
                Ok(AdaStmt::Return(value))
            }
            AdaToken::If => self.parse_if_stmt(),
            AdaToken::Case => self.parse_case_stmt(),
            AdaToken::While => self.parse_while_loop(),
            AdaToken::For => self.parse_for_loop(),
            AdaToken::Loop => self.parse_simple_loop(),
            AdaToken::Exit => {
                self.advance();
                let condition = if self.eat(&AdaToken::When) {
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                self.expect_semicolon()?;
                Ok(AdaStmt::Exit { condition })
            }
            AdaToken::Declare => self.parse_block_stmt(),
            AdaToken::Begin => {
                self.advance();
                let body = self.parse_stmt_list()?;
                self.expect(&AdaToken::End)?;
                self.expect_semicolon()?;
                Ok(AdaStmt::Block {
                    declarations: Vec::new(),
                    body,
                })
            }
            AdaToken::Raise => {
                self.advance();
                let exception = self.expect_identifier()?;
                let message = if self.eat(&AdaToken::With) {
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                self.expect_semicolon()?;
                Ok(AdaStmt::Raise { exception, message })
            }
            AdaToken::Pragma => {
                self.advance();
                let name = self.expect_identifier()?;
                let args = if self.eat(&AdaToken::LParen) {
                    let a = self.parse_expr_list()?;
                    self.expect(&AdaToken::RParen)?;
                    a
                } else {
                    Vec::new()
                };
                self.expect_semicolon()?;
                Ok(AdaStmt::Pragma { name, args })
            }
            AdaToken::Accept => {
                self.advance();
                let entry_name = self.expect_identifier()?;
                let params = if self.eat(&AdaToken::LParen) {
                    let p = self.parse_param_list()?;
                    self.expect(&AdaToken::RParen)?;
                    p
                } else {
                    Vec::new()
                };
                if self.eat(&AdaToken::Do) {
                    let body = self.parse_stmt_list()?;
                    self.expect(&AdaToken::End)?;
                    if let AdaToken::Identifier(_) = self.current() {
                        self.advance();
                    }
                    self.expect_semicolon()?;
                    Ok(AdaStmt::Accept { entry_name, params, body })
                } else {
                    self.expect_semicolon()?;
                    Ok(AdaStmt::Accept { entry_name, params, body: Vec::new() })
                }
            }
            AdaToken::Delay => {
                self.advance();
                let is_until = self.eat(&AdaToken::Until);
                let duration = self.parse_expression()?;
                self.expect_semicolon()?;
                Ok(AdaStmt::Delay { duration, is_until })
            }
            AdaToken::Select => {
                self.advance();
                // Parse select alternatives
                let mut alternatives = Vec::new();
                loop {
                    if self.eat(&AdaToken::Terminate) {
                        self.expect_semicolon()?;
                        alternatives.push(AdaSelectAlternative::Terminate);
                    } else if matches!(self.current(), AdaToken::Else) {
                        self.advance();
                        let body = self.parse_stmt_list()?;
                        alternatives.push(AdaSelectAlternative::Else { body });
                    } else if matches!(self.current(), AdaToken::Accept) {
                        let stmt = self.parse_statement()?;
                        if let AdaStmt::Accept { entry_name, params, body } = stmt {
                            alternatives.push(AdaSelectAlternative::Accept {
                                guard: None,
                                entry_name,
                                params,
                                body,
                            });
                        }
                    } else if matches!(self.current(), AdaToken::Delay) {
                        let stmt = self.parse_statement()?;
                        if let AdaStmt::Delay { duration, .. } = stmt {
                            alternatives.push(AdaSelectAlternative::Delay {
                                guard: None,
                                duration,
                                body: Vec::new(),
                            });
                        }
                    } else {
                        break;
                    }
                    if !self.eat(&AdaToken::Or) {
                        break;
                    }
                }
                self.expect(&AdaToken::End)?;
                self.expect(&AdaToken::Select)?;
                self.expect_semicolon()?;
                Ok(AdaStmt::Select { alternatives })
            }
            AdaToken::Abort => {
                self.advance();
                let mut task_names = vec![self.expect_identifier()?];
                while self.eat(&AdaToken::Comma) {
                    task_names.push(self.expect_identifier()?);
                }
                self.expect_semicolon()?;
                Ok(AdaStmt::Abort { task_names })
            }
            AdaToken::Requeue => {
                self.advance();
                let entry_name = self.expect_identifier()?;
                let with_abort = if self.eat(&AdaToken::With) {
                    self.expect(&AdaToken::Abort)?;
                    true
                } else {
                    false
                };
                self.expect_semicolon()?;
                Ok(AdaStmt::Requeue { entry_name, with_abort })
            }
            AdaToken::Goto => {
                self.advance();
                let label = self.expect_identifier()?;
                self.expect_semicolon()?;
                Ok(AdaStmt::Goto { label })
            }
            AdaToken::Identifier(_) => {
                // Could be assignment (X := ...) or procedure call (Proc(...))
                let name_or_expr = self.parse_expression()?;

                if self.eat(&AdaToken::Assign) {
                    let value = self.parse_expression()?;
                    self.expect_semicolon()?;
                    Ok(AdaStmt::Assign {
                        target: name_or_expr,
                        value,
                    })
                } else {
                    // Procedure call
                    self.expect_semicolon()?;
                    match name_or_expr {
                        AdaExpr::Call { name, args } => {
                            Ok(AdaStmt::ProcedureCall { name, args })
                        }
                        AdaExpr::QualifiedName { prefix, name } => {
                            Ok(AdaStmt::ProcedureCall {
                                name: format!("{}.{}", prefix, name),
                                args: Vec::new(),
                            })
                        }
                        AdaExpr::Identifier(name) => {
                            Ok(AdaStmt::ProcedureCall {
                                name,
                                args: Vec::new(),
                            })
                        }
                        AdaExpr::FieldAccess { object, field } => {
                            // Field access as procedure call: Pkg.Proc
                            Ok(AdaStmt::ProcedureCall {
                                name: field,
                                args: Vec::new(),
                            })
                        }
                        other => {
                            // Expression statement (side-effect expression)
                            Ok(AdaStmt::ProcedureCall {
                                name: format!("{:?}", other),
                                args: Vec::new(),
                            })
                        }
                    }
                }
            }
            other => Err(format!("Unexpected statement token: {:?}", other)),
        }
    }

    fn parse_if_stmt(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::If)?;
        let condition = self.parse_expression()?;
        self.expect(&AdaToken::Then)?;
        let then_body = self.parse_stmt_list()?;

        let mut elsif_parts = Vec::new();
        while self.eat(&AdaToken::Elsif) {
            let cond = self.parse_expression()?;
            self.expect(&AdaToken::Then)?;
            let body = self.parse_stmt_list()?;
            elsif_parts.push((cond, body));
        }

        let else_body = if self.eat(&AdaToken::Else) {
            Some(self.parse_stmt_list()?)
        } else {
            None
        };

        self.expect(&AdaToken::End)?;
        self.expect(&AdaToken::If)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::If {
            condition,
            then_body,
            elsif_parts,
            else_body,
        })
    }

    fn parse_case_stmt(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::Case)?;
        let expr = self.parse_expression()?;
        self.expect(&AdaToken::Is)?;

        let mut alternatives = Vec::new();
        while self.eat(&AdaToken::When) {
            let choices = self.parse_choice_list()?;
            self.expect(&AdaToken::Arrow)?;
            let body = self.parse_stmt_list()?;
            alternatives.push(AdaCaseAlternative { choices, body });
        }

        self.expect(&AdaToken::End)?;
        self.expect(&AdaToken::Case)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::Case {
            expr,
            alternatives,
        })
    }

    fn parse_choice_list(&mut self) -> Result<Vec<AdaChoice>, String> {
        let mut choices = Vec::new();
        loop {
            if self.eat(&AdaToken::Others) {
                choices.push(AdaChoice::Others);
            } else {
                let expr = self.parse_expression()?;
                if self.eat(&AdaToken::DoubleDot) {
                    let high = self.parse_expression()?;
                    choices.push(AdaChoice::Range(expr, high));
                } else {
                    choices.push(AdaChoice::Expr(expr));
                }
            }
            if !self.eat(&AdaToken::Pipe) {
                break;
            }
        }
        Ok(choices)
    }

    fn parse_while_loop(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::While)?;
        let condition = self.parse_expression()?;
        self.expect(&AdaToken::Loop)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;
        self.expect(&AdaToken::Loop)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::WhileLoop { condition, body })
    }

    fn parse_for_loop(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::For)?;
        let var = self.expect_identifier()?;
        self.expect(&AdaToken::In)?;
        let reverse = self.eat(&AdaToken::Reverse);
        let low = self.parse_expression()?;
        self.expect(&AdaToken::DoubleDot)?;
        let high = self.parse_expression()?;
        self.expect(&AdaToken::Loop)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;
        self.expect(&AdaToken::Loop)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::ForLoop {
            var,
            reverse,
            low,
            high,
            body,
        })
    }

    fn parse_simple_loop(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::Loop)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;
        self.expect(&AdaToken::Loop)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::Loop { body })
    }

    fn parse_block_stmt(&mut self) -> Result<AdaStmt, String> {
        self.expect(&AdaToken::Declare)?;
        let declarations = self.parse_declarations()?;
        self.expect(&AdaToken::Begin)?;
        let body = self.parse_stmt_list()?;
        self.expect(&AdaToken::End)?;
        self.expect_semicolon()?;

        Ok(AdaStmt::Block {
            declarations,
            body,
        })
    }

    // ========== Expressions ==========

    fn parse_expression(&mut self) -> Result<AdaExpr, String> {
        self.parse_logical_expr()
    }

    fn parse_logical_expr(&mut self) -> Result<AdaExpr, String> {
        let mut left = self.parse_comparison()?;

        loop {
            let op = match self.current() {
                AdaToken::And => {
                    self.advance();
                    if self.eat(&AdaToken::Then) {
                        AdaLogicalOp::AndThen
                    } else {
                        AdaLogicalOp::And
                    }
                }
                AdaToken::Or => {
                    self.advance();
                    if self.eat(&AdaToken::Else) {
                        AdaLogicalOp::OrElse
                    } else {
                        AdaLogicalOp::Or
                    }
                }
                AdaToken::Xor => {
                    self.advance();
                    AdaLogicalOp::Xor
                }
                _ => break,
            };

            let right = self.parse_comparison()?;
            left = AdaExpr::LogicalOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<AdaExpr, String> {
        let mut left = self.parse_additive()?;

        if let Some(op) = self.match_cmp_op() {
            let right = self.parse_additive()?;
            left = AdaExpr::Comparison {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        // Membership test: X in Low .. High
        if self.eat(&AdaToken::In) {
            let low = self.parse_additive()?;
            self.expect(&AdaToken::DoubleDot)?;
            let high = self.parse_additive()?;
            left = AdaExpr::InRange {
                expr: Box::new(left),
                low: Box::new(low),
                high: Box::new(high),
            };
        }

        Ok(left)
    }

    fn match_cmp_op(&mut self) -> Option<AdaCmpOp> {
        match self.current() {
            AdaToken::Eq => { self.advance(); Some(AdaCmpOp::Eq) }
            AdaToken::NotEq => { self.advance(); Some(AdaCmpOp::Ne) }
            AdaToken::Less => { self.advance(); Some(AdaCmpOp::Lt) }
            AdaToken::LessEq => { self.advance(); Some(AdaCmpOp::Le) }
            AdaToken::Greater => { self.advance(); Some(AdaCmpOp::Gt) }
            AdaToken::GreaterEq => { self.advance(); Some(AdaCmpOp::Ge) }
            _ => None,
        }
    }

    fn parse_additive(&mut self) -> Result<AdaExpr, String> {
        let mut left = self.parse_multiplicative()?;

        loop {
            match self.current() {
                AdaToken::Plus => {
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Add,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                AdaToken::Minus => {
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Sub,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                AdaToken::Ampersand => {
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = AdaExpr::Concat {
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<AdaExpr, String> {
        let mut left = self.parse_exponent()?;

        loop {
            match self.current() {
                AdaToken::Star => {
                    self.advance();
                    let right = self.parse_exponent()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Mul,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                AdaToken::Slash => {
                    self.advance();
                    let right = self.parse_exponent()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Div,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                AdaToken::Mod => {
                    self.advance();
                    let right = self.parse_exponent()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Mod,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                AdaToken::Rem => {
                    self.advance();
                    let right = self.parse_exponent()?;
                    left = AdaExpr::BinaryOp {
                        op: AdaBinOp::Rem,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_exponent(&mut self) -> Result<AdaExpr, String> {
        let base = self.parse_unary()?;
        if self.eat(&AdaToken::Exponent) {
            let exp = self.parse_unary()?;
            Ok(AdaExpr::Exponent {
                base: Box::new(base),
                exponent: Box::new(exp),
            })
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<AdaExpr, String> {
        match self.current() {
            AdaToken::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(AdaExpr::UnaryOp {
                    op: AdaUnaryOp::Neg,
                    expr: Box::new(expr),
                })
            }
            AdaToken::Not => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(AdaExpr::UnaryOp {
                    op: AdaUnaryOp::Not,
                    expr: Box::new(expr),
                })
            }
            AdaToken::Abs => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(AdaExpr::Abs(Box::new(expr)))
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<AdaExpr, String> {
        let mut expr = self.parse_primary()?;

        loop {
            match self.current() {
                AdaToken::LParen => {
                    // Function call or array indexing: Name(args)
                    self.advance();
                    if let AdaExpr::Identifier(ref name) = expr {
                        // Check if it looks like a named parameter call
                        if self.is_named_call() {
                            let args = self.parse_named_args()?;
                            self.expect(&AdaToken::RParen)?;
                            expr = AdaExpr::NamedCall {
                                name: name.clone(),
                                args,
                            };
                            continue;
                        }
                        let args = self.parse_expr_list()?;
                        self.expect(&AdaToken::RParen)?;
                        if args.len() == 1 {
                            // Could be array index or type conversion or function call
                            // We'll treat it as a call (the IR converter will decide)
                            expr = AdaExpr::Call {
                                name: name.clone(),
                                args,
                            };
                        } else {
                            expr = AdaExpr::Call {
                                name: name.clone(),
                                args,
                            };
                        }
                    } else {
                        let index = self.parse_expression()?;
                        self.expect(&AdaToken::RParen)?;
                        expr = AdaExpr::Index {
                            object: Box::new(expr),
                            index: Box::new(index),
                        };
                    }
                }
                AdaToken::Dot => {
                    self.advance();
                    if matches!(self.current(), AdaToken::Identifier(ref n) if n == "all") {
                        self.advance();
                        expr = AdaExpr::Deref(Box::new(expr));
                    } else {
                        let field = self.expect_identifier()?;
                        // Check for qualified call: Pkg.Proc(args)
                        if self.current() == &AdaToken::LParen {
                            if let AdaExpr::Identifier(ref prefix) = expr {
                                let full_name = format!("{}.{}", prefix, field);
                                self.advance(); // skip (
                                let args = self.parse_expr_list()?;
                                self.expect(&AdaToken::RParen)?;
                                expr = AdaExpr::Call {
                                    name: full_name,
                                    args,
                                };
                                continue;
                            }
                        }
                        expr = AdaExpr::FieldAccess {
                            object: Box::new(expr),
                            field,
                        };
                    }
                }
                AdaToken::Apostrophe => {
                    self.advance();
                    // Attribute or qualified expression
                    if self.eat(&AdaToken::LParen) {
                        // Qualified expression: Type'(Expr)
                        let inner = self.parse_expression()?;
                        self.expect(&AdaToken::RParen)?;
                        if let AdaExpr::Identifier(ref name) = expr {
                            expr = AdaExpr::QualifiedExpr {
                                type_name: name.clone(),
                                expr: Box::new(inner),
                            };
                        }
                    } else {
                        let attr = self.expect_identifier()?;
                        expr = AdaExpr::Attribute {
                            object: Box::new(expr),
                            attribute: attr,
                        };
                    }
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<AdaExpr, String> {
        match self.current().clone() {
            AdaToken::IntLiteral(n) => {
                self.advance();
                Ok(AdaExpr::IntLiteral(n))
            }
            AdaToken::FloatLiteral(f) => {
                self.advance();
                Ok(AdaExpr::FloatLiteral(FloatWrapper(f)))
            }
            AdaToken::BasedLiteral(n) => {
                self.advance();
                Ok(AdaExpr::IntLiteral(n))
            }
            AdaToken::StringLiteral(s) => {
                self.advance();
                Ok(AdaExpr::StringLiteral(s))
            }
            AdaToken::CharLiteral(c) => {
                self.advance();
                Ok(AdaExpr::CharLiteral(c))
            }
            AdaToken::Null => {
                self.advance();
                Ok(AdaExpr::Null)
            }
            AdaToken::New => {
                self.advance();
                let type_name = self.parse_dotted_name()?;
                let init = if self.eat(&AdaToken::Apostrophe) {
                    self.expect(&AdaToken::LParen)?;
                    let expr = self.parse_expression()?;
                    self.expect(&AdaToken::RParen)?;
                    Some(Box::new(expr))
                } else {
                    None
                };
                Ok(AdaExpr::Allocator {
                    alloc_type: type_name,
                    init_value: init,
                })
            }
            AdaToken::LParen => {
                self.advance();
                
                // Check for quantified expression: (for all I in ... => ...)
                if matches!(self.current(), AdaToken::For) {
                    return self.parse_quantified_expr();
                }
                
                // Check for if expression: (if Cond then Expr else Expr)
                if matches!(self.current(), AdaToken::If) {
                    return self.parse_if_expr();
                }
                
                // Check for case expression: (case X is when ...)
                if matches!(self.current(), AdaToken::Case) {
                    return self.parse_case_expr();
                }
                
                // Check for named aggregate: (Name => Value, ...)
                if self.is_named_aggregate() {
                    let args = self.parse_named_aggregate_elements()?;
                    self.expect(&AdaToken::RParen)?;
                    return Ok(AdaExpr::NamedAggregate(args));
                }
                
                let first = self.parse_expression()?;
                
                // Check if this becomes a named aggregate after first expr
                if self.eat(&AdaToken::Arrow) {
                    // Named aggregate starting with identifier
                    if let AdaExpr::Identifier(name) = first {
                        let value = self.parse_expression()?;
                        let mut elements = vec![(name, value)];
                        while self.eat(&AdaToken::Comma) {
                            let n = self.expect_identifier()?;
                            self.expect(&AdaToken::Arrow)?;
                            let v = self.parse_expression()?;
                            elements.push((n, v));
                        }
                        self.expect(&AdaToken::RParen)?;
                        return Ok(AdaExpr::NamedAggregate(elements));
                    }
                }
                
                if self.eat(&AdaToken::Comma) {
                    // Positional aggregate: (expr, expr, ...)
                    let mut elements = vec![first];
                    elements.push(self.parse_expression()?);
                    while self.eat(&AdaToken::Comma) {
                        elements.push(self.parse_expression()?);
                    }
                    self.expect(&AdaToken::RParen)?;
                    Ok(AdaExpr::Aggregate(elements))
                } else {
                    // Parenthesized expression
                    self.expect(&AdaToken::RParen)?;
                    Ok(first)
                }
            }
            AdaToken::Identifier(name) => {
                self.advance();
                // Check for True/False as boolean
                match name.as_str() {
                    "True" => Ok(AdaExpr::BoolLiteral(true)),
                    "False" => Ok(AdaExpr::BoolLiteral(false)),
                    _ => Ok(AdaExpr::Identifier(name)),
                }
            }
            other => Err(format!("Unexpected expression token: {:?}", other)),
        }
    }

    fn parse_expr_list(&mut self) -> Result<Vec<AdaExpr>, String> {
        let mut exprs = Vec::new();
        if matches!(self.current(), AdaToken::RParen) {
            return Ok(exprs);
        }
        exprs.push(self.parse_expression()?);
        while self.eat(&AdaToken::Comma) {
            exprs.push(self.parse_expression()?);
        }
        Ok(exprs)
    }

    fn is_named_call(&self) -> bool {
        // Look ahead: Identifier => ...
        if let AdaToken::Identifier(_) = self.current() {
            if let Some(AdaToken::Arrow) = self.tokens.get(self.pos + 1) {
                return true;
            }
        }
        false
    }

    // ========== Ada 2012 Expressions ==========

    fn parse_quantified_expr(&mut self) -> Result<AdaExpr, String> {
        // Already inside '(' and current is 'for'
        self.expect(&AdaToken::For)?;
        let quantifier = if self.eat(&AdaToken::All) {
            AdaQuantifier::ForAll
        } else if self.eat(&AdaToken::Some) {
            AdaQuantifier::ForSome
        } else {
            return Err("Expected 'all' or 'some' after 'for' in quantified expression".to_string());
        };
        let var = self.expect_identifier()?;
        self.expect(&AdaToken::In)?;
        let range_low = self.parse_expression()?;
        self.expect(&AdaToken::DoubleDot)?;
        let range_high = self.parse_expression()?;
        self.expect(&AdaToken::Arrow)?;
        let predicate = self.parse_expression()?;
        self.expect(&AdaToken::RParen)?;
        Ok(AdaExpr::QuantifiedExpr {
            quantifier,
            var,
            range_low: Box::new(range_low),
            range_high: Box::new(range_high),
            predicate: Box::new(predicate),
        })
    }

    fn parse_if_expr(&mut self) -> Result<AdaExpr, String> {
        // Already inside '(' and current is 'if'
        self.expect(&AdaToken::If)?;
        let condition = self.parse_expression()?;
        self.expect(&AdaToken::Then)?;
        let then_expr = self.parse_expression()?;
        self.expect(&AdaToken::Else)?;
        let else_expr = self.parse_expression()?;
        self.expect(&AdaToken::RParen)?;
        Ok(AdaExpr::IfExpr {
            condition: Box::new(condition),
            then_expr: Box::new(then_expr),
            else_expr: Box::new(else_expr),
        })
    }

    fn parse_case_expr(&mut self) -> Result<AdaExpr, String> {
        // Already inside '(' and current is 'case'
        self.expect(&AdaToken::Case)?;
        let selector = self.parse_expression()?;
        self.expect(&AdaToken::Is)?;
        let mut alternatives = Vec::new();
        while self.eat(&AdaToken::When) {
            let mut choices = Vec::new();
            loop {
                if self.eat(&AdaToken::Others) {
                    choices.push(AdaChoice::Others);
                } else {
                    let expr = self.parse_expression()?;
                    if self.eat(&AdaToken::DoubleDot) {
                        let high = self.parse_expression()?;
                        choices.push(AdaChoice::Range(expr, high));
                    } else {
                        choices.push(AdaChoice::Expr(expr));
                    }
                }
                if !self.eat(&AdaToken::Pipe) {
                    break;
                }
            }
            self.expect(&AdaToken::Arrow)?;
            let value = self.parse_expression()?;
            alternatives.push((choices, value));
            // Comma separates alternatives in case expressions
            if !self.eat(&AdaToken::Comma) {
                break;
            }
        }
        self.expect(&AdaToken::RParen)?;
        Ok(AdaExpr::CaseExpr {
            selector: Box::new(selector),
            alternatives,
        })
    }

    fn is_named_aggregate(&self) -> bool {
        // Look ahead: Identifier => ... or others => ...
        match self.current() {
            AdaToken::Identifier(_) => {
                matches!(self.tokens.get(self.pos + 1), Some(AdaToken::Arrow))
            }
            AdaToken::Others => {
                matches!(self.tokens.get(self.pos + 1), Some(AdaToken::Arrow))
            }
            _ => false,
        }
    }

    fn parse_named_aggregate_elements(&mut self) -> Result<Vec<(String, AdaExpr)>, String> {
        let mut elements = Vec::new();
        loop {
            let name = if self.eat(&AdaToken::Others) {
                "others".to_string()
            } else {
                self.expect_identifier()?
            };
            self.expect(&AdaToken::Arrow)?;
            let value = self.parse_expression()?;
            elements.push((name, value));
            if !self.eat(&AdaToken::Comma) {
                break;
            }
        }
        Ok(elements)
    }

    fn parse_named_args(&mut self) -> Result<Vec<(String, AdaExpr)>, String> {
        let mut args = Vec::new();
        loop {
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Arrow)?;
            let value = self.parse_expression()?;
            args.push((name, value));
            if !self.eat(&AdaToken::Comma) {
                break;
            }
        }
        Ok(args)
    }

    // ========== Generic (Ada 83/95) ==========

    fn parse_generic(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Generic)?;

        // Parse generic formal part
        let mut formal_params = Vec::new();
        while !matches!(
            self.current(),
            AdaToken::Package | AdaToken::Procedure | AdaToken::Function | AdaToken::Eof
        ) {
            let formal = self.parse_generic_formal()?;
            formal_params.push(formal);
        }

        // Now parse the actual package/subprogram
        match self.current().clone() {
            AdaToken::Package => {
                self.advance();
                let name = self.parse_dotted_name()?;
                self.expect(&AdaToken::Is)?;

                if self.eat(&AdaToken::New) {
                    // Generic instantiation in generic context
                    let generic_name = self.parse_dotted_name()?;
                    let actuals = if self.eat(&AdaToken::LParen) {
                        let a = self.parse_expr_list()?;
                        self.expect(&AdaToken::RParen)?;
                        a
                    } else {
                        Vec::new()
                    };
                    self.expect_semicolon()?;
                    Ok(AdaTopLevel::GenericInstantiation {
                        kind: "package".to_string(),
                        name,
                        generic_name,
                        actuals,
                    })
                } else {
                    let mut declarations = Vec::new();
                    let mut private_decls = Vec::new();
                    let mut in_private = false;

                    while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                        if self.eat(&AdaToken::Private) {
                            in_private = true;
                            continue;
                        }
                        let decl = self.parse_declaration()?;
                        if in_private {
                            private_decls.push(decl);
                        } else {
                            declarations.push(decl);
                        }
                    }

                    self.expect(&AdaToken::End)?;
                    if let AdaToken::Identifier(_) = self.current() {
                        self.parse_dotted_name()?;
                    }
                    self.expect_semicolon()?;

                    Ok(AdaTopLevel::GenericPackageSpec {
                        formal_params,
                        name,
                        declarations,
                        private_decls,
                    })
                }
            }
            AdaToken::Procedure => {
                self.advance();
                let name = self.expect_identifier()?;
                let params = if self.eat(&AdaToken::LParen) {
                    let p = self.parse_param_list()?;
                    self.expect(&AdaToken::RParen)?;
                    p
                } else {
                    Vec::new()
                };
                let aspects = self.parse_aspects()?;
                self.expect(&AdaToken::Is)?;
                let declarations = self.parse_declarations()?;
                self.expect(&AdaToken::Begin)?;
                let body = self.parse_stmt_list()?;
                self.expect(&AdaToken::End)?;
                if let AdaToken::Identifier(_) = self.current() {
                    self.advance();
                }
                self.expect_semicolon()?;

                Ok(AdaTopLevel::GenericSubprogram {
                    formal_params,
                    name,
                    params,
                    return_type: None,
                    declarations,
                    body,
                    aspects,
                })
            }
            AdaToken::Function => {
                self.advance();
                let name = self.expect_identifier()?;
                let params = if self.eat(&AdaToken::LParen) {
                    let p = self.parse_param_list()?;
                    self.expect(&AdaToken::RParen)?;
                    p
                } else {
                    Vec::new()
                };
                self.expect(&AdaToken::Return)?;
                let return_type = self.parse_type_ref()?;
                let aspects = self.parse_aspects()?;
                self.expect(&AdaToken::Is)?;

                // Check for expression function: is (expr);
                if self.eat(&AdaToken::LParen) {
                    let expr = self.parse_expression()?;
                    self.expect(&AdaToken::RParen)?;
                    self.expect_semicolon()?;
                    return Ok(AdaTopLevel::ExpressionFunction {
                        name,
                        params,
                        return_type,
                        expr,
                        aspects,
                    });
                }

                let declarations = self.parse_declarations()?;
                self.expect(&AdaToken::Begin)?;
                let body = self.parse_stmt_list()?;
                self.expect(&AdaToken::End)?;
                if let AdaToken::Identifier(_) = self.current() {
                    self.advance();
                }
                self.expect_semicolon()?;

                Ok(AdaTopLevel::GenericSubprogram {
                    formal_params,
                    name,
                    params,
                    return_type: Some(return_type),
                    declarations,
                    body,
                    aspects,
                })
            }
            other => Err(format!("Expected package/procedure/function after generic, got {:?}", other)),
        }
    }

    fn parse_generic_formal(&mut self) -> Result<AdaDecl, String> {
        match self.current().clone() {
            AdaToken::Type => {
                self.advance();
                let name = self.expect_identifier()?;
                self.expect(&AdaToken::Is)?;

                let kind = if self.eat(&AdaToken::Private) {
                    GenericTypeKind::Private
                } else if self.eat(&AdaToken::Limited) {
                    self.expect(&AdaToken::Private)?;
                    GenericTypeKind::LimitedPrivate
                } else if self.eat(&AdaToken::Tagged) {
                    self.expect(&AdaToken::Private)?;
                    GenericTypeKind::TaggedPrivate
                } else if self.eat(&AdaToken::LParen) {
                    // type T is (<>)
                    self.expect(&AdaToken::BoxOp)?;
                    self.expect(&AdaToken::RParen)?;
                    GenericTypeKind::Discrete
                } else if self.eat(&AdaToken::Range) {
                    self.expect(&AdaToken::BoxOp)?;
                    GenericTypeKind::Integer
                } else if self.eat(&AdaToken::Digits) {
                    self.expect(&AdaToken::BoxOp)?;
                    GenericTypeKind::Float
                } else if self.eat(&AdaToken::Delta) {
                    self.expect(&AdaToken::BoxOp)?;
                    GenericTypeKind::Fixed
                } else if self.eat(&AdaToken::Access) {
                    let _target = self.parse_type_ref()?;
                    GenericTypeKind::Access
                } else {
                    GenericTypeKind::Private
                };
                self.expect_semicolon()?;
                Ok(AdaDecl::GenericFormalType { name, kind })
            }
            AdaToken::With => {
                self.advance();
                if self.eat(&AdaToken::Procedure) {
                    let name = self.expect_identifier()?;
                    let params = if self.eat(&AdaToken::LParen) {
                        let p = self.parse_param_list()?;
                        self.expect(&AdaToken::RParen)?;
                        p
                    } else {
                        Vec::new()
                    };
                    self.expect_semicolon()?;
                    Ok(AdaDecl::GenericFormalSubprogram {
                        name,
                        params,
                        return_type: None,
                    })
                } else if self.eat(&AdaToken::Function) {
                    let name = self.expect_identifier()?;
                    let params = if self.eat(&AdaToken::LParen) {
                        let p = self.parse_param_list()?;
                        self.expect(&AdaToken::RParen)?;
                        p
                    } else {
                        Vec::new()
                    };
                    self.expect(&AdaToken::Return)?;
                    let ret_type = self.parse_type_ref()?;
                    self.expect_semicolon()?;
                    Ok(AdaDecl::GenericFormalSubprogram {
                        name,
                        params,
                        return_type: Some(ret_type),
                    })
                } else {
                    Err("Expected procedure or function after 'with' in generic formal".to_string())
                }
            }
            AdaToken::Identifier(_) => {
                // Generic formal object: X : [in] Type
                let name = self.expect_identifier()?;
                self.expect(&AdaToken::Colon)?;
                let mode = self.parse_param_mode();
                let obj_type = self.parse_type_ref()?;
                self.expect_semicolon()?;
                Ok(AdaDecl::GenericFormalObject { name, mode, obj_type })
            }
            other => Err(format!("Unexpected generic formal: {:?}", other)),
        }
    }

    // ========== Task (Ada 95) ==========

    fn parse_task(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Task)?;

        if self.eat(&AdaToken::Body) {
            // task body Name is ... begin ... end Name;
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Is)?;
            let declarations = self.parse_declarations()?;
            self.expect(&AdaToken::Begin)?;
            let body = self.parse_stmt_list()?;

            // Handle exception handler in task body
            if self.eat(&AdaToken::Exception) {
                self.parse_exception_handlers()?;
            }

            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::TaskBody {
                name,
                declarations,
                body,
            })
        } else if self.eat(&AdaToken::Type) {
            // task type Name is ... end Name;
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Is)?;

            let mut entries = Vec::new();
            while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                if matches!(self.current(), AdaToken::Entry) {
                    entries.push(self.parse_entry_decl()?);
                } else {
                    // Skip pragmas etc.
                    let decl = self.parse_declaration()?;
                    entries.push(decl);
                }
            }
            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::TaskTypeDef {
                name,
                entries,
                body: None,
                declarations: Vec::new(),
            })
        } else {
            // Single task: task Name is ... end Name;
            let name = self.expect_identifier()?;

            if self.eat(&AdaToken::Semicolon) {
                // Task declaration without spec
                return Ok(AdaTopLevel::TaskTypeDef {
                    name,
                    entries: Vec::new(),
                    body: None,
                    declarations: Vec::new(),
                });
            }

            self.expect(&AdaToken::Is)?;
            let mut entries = Vec::new();
            while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                if matches!(self.current(), AdaToken::Entry) {
                    entries.push(self.parse_entry_decl()?);
                } else {
                    let decl = self.parse_declaration()?;
                    entries.push(decl);
                }
            }
            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::TaskTypeDef {
                name,
                entries,
                body: None,
                declarations: Vec::new(),
            })
        }
    }

    fn parse_entry_decl(&mut self) -> Result<AdaDecl, String> {
        self.expect(&AdaToken::Entry)?;
        let name = self.expect_identifier()?;
        let params = if self.eat(&AdaToken::LParen) {
            let p = self.parse_param_list()?;
            self.expect(&AdaToken::RParen)?;
            p
        } else {
            Vec::new()
        };
        self.expect_semicolon()?;
        Ok(AdaDecl::EntryDecl {
            name,
            params,
            family_index: None,
        })
    }

    // ========== Protected (Ada 95) ==========

    fn parse_protected(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::Protected)?;

        if self.eat(&AdaToken::Body) {
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Is)?;
            let declarations = self.parse_declarations()?;
            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::ProtectedBody {
                name,
                declarations,
            })
        } else if self.eat(&AdaToken::Type) {
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Is)?;

            let mut public_decls = Vec::new();
            let mut private_decls = Vec::new();
            let mut in_private = false;

            while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                if self.eat(&AdaToken::Private) {
                    in_private = true;
                    continue;
                }
                if matches!(self.current(), AdaToken::Entry) {
                    let entry = self.parse_entry_decl()?;
                    if in_private {
                        private_decls.push(entry);
                    } else {
                        public_decls.push(entry);
                    }
                } else {
                    let decl = self.parse_declaration()?;
                    if in_private {
                        private_decls.push(decl);
                    } else {
                        public_decls.push(decl);
                    }
                }
            }
            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::ProtectedTypeDef {
                name,
                public_decls,
                private_decls,
            })
        } else {
            // Single protected object
            let name = self.expect_identifier()?;
            self.expect(&AdaToken::Is)?;

            let mut public_decls = Vec::new();
            let mut private_decls = Vec::new();
            let mut in_private = false;

            while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                if self.eat(&AdaToken::Private) {
                    in_private = true;
                    continue;
                }
                if matches!(self.current(), AdaToken::Entry) {
                    let entry = self.parse_entry_decl()?;
                    if in_private {
                        private_decls.push(entry);
                    } else {
                        public_decls.push(entry);
                    }
                } else {
                    let decl = self.parse_declaration()?;
                    if in_private {
                        private_decls.push(decl);
                    } else {
                        public_decls.push(decl);
                    }
                }
            }
            self.expect(&AdaToken::End)?;
            if let AdaToken::Identifier(_) = self.current() {
                self.advance();
            }
            self.expect_semicolon()?;

            Ok(AdaTopLevel::ProtectedTypeDef {
                name,
                public_decls,
                private_decls,
            })
        }
    }

    // ========== Exception handlers ==========

    fn parse_exception_handlers(&mut self) -> Result<Vec<AdaExceptionHandler>, String> {
        let mut handlers = Vec::new();
        while self.eat(&AdaToken::When) {
            let mut exceptions = Vec::new();
            let mut choice_param = None;

            // Check for choice parameter: E : others =>
            let first = self.expect_identifier()?;
            if self.eat(&AdaToken::Colon) {
                choice_param = Some(first);
                exceptions.push(self.expect_identifier()?);
            } else {
                exceptions.push(first);
            }

            while self.eat(&AdaToken::Pipe) {
                exceptions.push(self.expect_identifier()?);
            }

            self.expect(&AdaToken::Arrow)?;
            let body = self.parse_stmt_list()?;

            handlers.push(AdaExceptionHandler {
                exceptions,
                choice_param,
                body,
            });
        }
        Ok(handlers)
    }

    // ========== Representation clauses ==========

    fn parse_representation_clause_top(&mut self) -> Result<AdaTopLevel, String> {
        self.expect(&AdaToken::For)?;
        let target = self.parse_dotted_name()?;

        if self.eat(&AdaToken::Apostrophe) {
            // for Type'Attribute use Expr;
            let attribute = self.expect_identifier()?;
            self.expect(&AdaToken::Use)?;
            let value = self.parse_expression()?;
            self.expect_semicolon()?;
            Ok(AdaTopLevel::Pragma {
                name: format!("rep_clause_{}_{}", target, attribute),
                args: vec![value],
            })
        } else if self.eat(&AdaToken::Use) {
            // for Type use record ... end record;
            if self.eat(&AdaToken::Record) {
                // Skip record representation fields for now
                while !matches!(self.current(), AdaToken::End | AdaToken::Eof) {
                    self.advance();
                }
                self.expect(&AdaToken::End)?;
                self.expect(&AdaToken::Record)?;
                self.expect_semicolon()?;
                Ok(AdaTopLevel::Pragma {
                    name: format!("record_rep_{}", target),
                    args: vec![],
                })
            } else {
                let value = self.parse_expression()?;
                self.expect_semicolon()?;
                Ok(AdaTopLevel::Pragma {
                    name: format!("rep_{}", target),
                    args: vec![value],
                })
            }
        } else {
            Err(format!("Expected ' or use after for {}", target))
        }
    }
}
