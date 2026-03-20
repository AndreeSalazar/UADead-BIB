// ============================================================
// UADead-BIB Ada Frontend — Complete Pipeline
// ============================================================
// Ada 83/95/2012 → UADead-BIB IR pipeline
//
// Ada Source → AdaLexer → AdaParser → AdaAST → AdaToIR → Program
//
// Modules:
//   ada_lexer    — Tokenizer: Ada source → AdaToken stream
//   ada_ast      — Ada AST types (AdaExpr, AdaStmt, AdaUnit, etc.)
//   ada_types    — Ada type system (range types, contracts, records)
//   ada_parser   — Recursive descent: AdaToken → Ada AST
//   ada_to_ir    — Ada AST → ADead-BIB IR (Program/Function/Stmt/Expr)
//
// Filosofía UADead-BIB:
//   - Sin mut → solo def inmutable
//   - Range types obligatorios
//   - Contratos Pre/Post
//   - UB imposible por diseño
//   - Compatible C ABI: pragma Import(C, ...)
//   - Nivel DoD/militar
//   - Sin GC, sin runtime
//
// Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈
// ============================================================

pub mod ada_ast;
pub mod ada_lexer;
pub mod ada_parser;
pub mod ada_to_ir;
pub mod ada_types;
