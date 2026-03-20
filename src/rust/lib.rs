// ============================================================
// UADead-BIB v1.0 - Ada + C Compiler
// ============================================================
// U = Universal | ADead = ASM Dead | BIB = Binary Is Binary
//
// Philosophy:
//   Jean Ichbiah (Ada 83): 'reliability over convenience'
//   Tucker Taft (Ada 95): 'the language should prevent errors'
//   Dennis Ritchie: 'small is beautiful'
//   UADead-BIB 2026: Ada + C sin GNAT sin GCC sin LLVM 💀🦈🇵🇪
//
// Pipeline Ada: Ada Source → AdaLexer → AdaParser → AdaAST
//               → AdaToIR → UB_Detector → Optimizer → ISA → PE/ELF
//
// Pipeline C:   C Source → CPreprocessor → CLexer → CParser
//               → CToIR → UB_Detector → Optimizer → ISA → PE/ELF
//
// Backend heredado 100% de ADead-BIB v8.0
// Sin C++ — Solo Ada 83/95/2012 + C99/C11
// ============================================================

// ── Core modules ─────────────────────────────────────────────
pub mod backend;
pub mod bg;
pub mod builder;
pub mod cache;
pub mod cli;
pub mod frontend;
pub mod isa;
pub mod optimizer;
pub mod output;
pub mod preprocessor;
pub mod runtime;
pub mod stdlib;

// Middle-end (IR and passes — heredado de ADead-BIB)
pub mod middle;

// Toolchain compatibility (GCC/LLVM/MSVC flag emulation)
pub mod toolchain;

// ── Backend re-exports ───────────────────────────────────────
pub use backend::cpu::flat_binary::FlatBinaryGenerator;
pub use backend::elf;
pub use backend::pe;

// ── Security module ──────────────────────────────────────────
pub use bg::{BinaryGuardian, SecurityLevel, SecurityPolicy, Verdict};

// ── Frontend re-exports ──────────────────────────────────────
pub use frontend::ast;
pub use frontend::c;
pub use frontend::ada;
pub use frontend::type_checker;

// ── ISA layer re-exports ─────────────────────────────────────
pub use isa::codegen;
pub use isa::isa_compiler::IsaCompiler;

// ── ISA v8.0: 256-bit pipeline ───────────────────────────────
pub use isa::bit_resolver::{BitResolver, BitTarget};
pub use isa::soa_optimizer::SoaOptimizer;
pub use isa::vex_emitter::VexEmitter;
pub use isa::ymm_allocator::YmmAllocator;

// ── Runtime re-exports ───────────────────────────────────────
pub use runtime::{CPUFeatures, ComputeBackend};

// ── Middle-end re-exports ────────────────────────────────────
pub use middle::ir::{Function as IRFunction, Module as IRModule, Type as IRType};
pub use middle::lowering::lower_to_ir;
pub use middle::passes::{OptLevel, PassManager};
pub use middle::ub_detector::{UBDetector, UBKind, UBReport};

// ── Preprocessor re-exports (Sin CMake, Sin Linker — NUNCA) ─
pub use preprocessor::{HeaderResolver, MacroExpander, SymbolDedup};

// ── Standard Library re-exports (Sin libc externa) ──────────
pub use stdlib::HeaderMain;

// ── Cache re-exports (fastos.bib system v2) ─────────────────
pub use cache::ADeadCache;

// ── Output re-exports (Sin linker externo) ──────────────────
pub use output::OutputFormat;

// ── Toolchain Heritage re-exports ───────────────────────────
pub use toolchain::llvm_attrs::{LlvmAttribute, LlvmCallingConv, LlvmIntrinsic};
pub use toolchain::gcc_builtins::{GccAttribute, GccBuiltin};
pub use toolchain::gcc_compat::{parse_gcc_flag, GccFlagResult, GccOptLevel};
pub use toolchain::clang_compat::{parse_clang_flag, ClangFlagResult};
pub use toolchain::msvc_compat::{MsvcCallingConv, MsvcDeclspec, MsvcExtension, MsvcPragma};
pub use toolchain::calling_conventions::{
    detect_convention, shadow_space, CallFrame, CallingConvention,
};
pub use toolchain::cpp_name_mangler::{ManglerContext, ManglingStyle, NameMangler};
