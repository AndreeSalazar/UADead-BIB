// ============================================================
// UADead-BIB Standard Library v1.0
// ============================================================
// PROPIA — Sin libc externa — Sin linker — Sin GNAT
//
// C: fastos_*.rs implementa funciones usando syscalls/x87/SSE2
// Ada: ada/*.rs implementa paquetes estándar Ada 83/95/2012
//
// header_main.h hereda TODO automáticamente (C).
// Ada.* packages disponibles via with clause.
// Tree shaking garantiza que solo lo usado llega al binario.
// ============================================================

pub mod header_main;
pub mod c;
pub mod ada;

#[cfg(test)]
mod integration_tests;
#[cfg(test)]
mod canon_tests;
#[cfg(test)]
mod fase_tests;

pub use header_main::HeaderMain;
pub use ada::get_ada_package;
pub use ada::is_ada_stdlib_symbol;
