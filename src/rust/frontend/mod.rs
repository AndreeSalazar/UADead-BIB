// ============================================================
// UADead-BIB Frontend v1.0
// Ada + C Native Frontends — Sin GNAT, Sin GCC, Sin C++
// ============================================================

pub mod ast;
pub mod ada;
pub mod c;
pub mod type_checker;
pub mod types;

// Legacy modules kept for compatibility but not actively used
#[allow(dead_code)]
pub mod lexer;
#[allow(dead_code)]
pub mod parser;
