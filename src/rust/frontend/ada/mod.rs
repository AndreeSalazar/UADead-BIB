// ============================================================
// UADead-BIB Ada Frontend — Complete Pipeline
// ============================================================
// Ada 83/95/2012 → UADead-BIB IR → Machine Code
//
// Pipeline:
//   Ada Source → AdaLexer → AdaParser → AdaAST 
//             → AdaUBDetector → AdaToIR → Program → ISA → PE/ELF
//
// Modules:
//   ada_lexer       — Tokenizer: Ada source → AdaToken stream
//   ada_ast         — Ada AST types (AdaExpr, AdaStmt, AdaUnit, etc.)
//   ada_types       — Ada type system (range types, contracts, records)
//   ada_parser      — Recursive descent: AdaToken → Ada AST
//   ada_to_ir       — Ada AST → UADead-BIB IR (Program/Function/Stmt/Expr)
//   ada_ub_detector — Strict UB detection (NO ambiguity, NO implicit mut)
//   ada_interop     — pragma Import/Export for C interoperability
//
// Filosofía UADead-BIB:
//   - Sin mut implícito → todo explícito
//   - Range types obligatorios
//   - Contratos Pre/Post (Ada 2012)
//   - UB imposible por diseño — detector estricto
//   - Compatible C ABI: pragma Import(C, ...)
//   - Nivel DoD/militar
//   - Sin GC, sin runtime externo
//   - Directo a Machine Code (x86-64)
//
// Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈
// ============================================================

pub mod ada_ast;
pub mod ada_lexer;
pub mod ada_parser;
pub mod ada_to_ir;
pub mod ada_types;
pub mod ada_ub_detector;
pub mod ada_interop;
