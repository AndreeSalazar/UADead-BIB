# UADead-BIB v5.0

## Ada + C Native Compiler — Zero UB Tolerance

**Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB.** 💀🦈🇵🇪

```
  ██╗   ██╗ █████╗ ██████╗ ███████╗ █████╗ ██████╗
  ██║   ██║██╔══██╗██╔══██╗██╔════╝██╔══██╗██╔══██╗
  ██║   ██║███████║██║  ██║█████╗  ███████║██║  ██║
  ██║   ██║██╔══██║██║  ██║██╔══╝  ██╔══██║██║  ██║
  ╚██████╔╝██║  ██║██████╔╝███████╗██║  ██║██████╔╝
   ╚═════╝ ╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝

  Universal Ada Dead — Binary Is Binary
  Compilador nativo Ada + C → x86-64 Machine Code
  100% self-sufficient — Sin dependencias externas
```

## Filosofía

- 💀 **UB = Compilación RECHAZADA** — Sin excepciones
- 💀 **Zero tolerance** — Si PUEDE haber UB, NO compila
- 💀 **35 checks estáticos** — Más estricto que cualquier compilador Ada
- 💀 **Sin runtime externo** — Todo compilado estáticamente
- 💀 **Sin GC** — Control total de memoria
- 💀 **Binary Is Binary** — Output directo a PE/ELF

## Características

- **Ada 83/95/2005/2012** — Soporte completo del estándar
- **C99/C11** — Frontend C completo con stdlib integrada
- **Interoperabilidad bidireccional** — Ada ↔ C en el mismo binario
- **UB Detector Ultra-Strict** — 35 tipos de violaciones detectadas
- **Type_Invariant** — Verificación profunda de invariantes Ada 2012
- **Default_Initial_Condition** — Condiciones de inicialización por defecto
- **Ejecución simulada** — Muestra estado final de variables al compilar
- **Test suite integrado** — `--run-all` ejecuta tests recursivamente

## Instalación

```bash
git clone https://github.com/AndreeSalazar/UADead-BIB.git
cd UADead-BIB
cargo build --release
```

## Uso

```bash
# Compilar Ada (auto-detección por extensión)
uadb hello.ada

# Compilar C
uadb programa.c

# Compilación explícita
uadb ada archivo.ada
uadb cc  archivo.c

# UB Detector (solo análisis, sin compilar)
uadb --ub-test archivo.ada

# Ejecutar toda la suite de tests
uadb --run-all Test_Ada/

# Probar el lexer
uadb --test-lexer archivo.ada

# Ver versión
uadb --version
```

## Pipeline de Compilación

```
Ada Source (.ada)          C Source (.c)
     │                          │
     ▼                          ▼
┌─────────┐                ┌─────────┐
│ AdaLexer│                │ CLexer  │
└────┬────┘                └────┬────┘
     ▼                          ▼
┌─────────┐                ┌─────────┐
│AdaParser│                │ CParser │
└────┬────┘                └────┬────┘
     ▼                          ▼
┌──────────────────────────────────────┐
│   🛡️ UB Detector (ULTRA STRICT)      │
│   35 checks — UB = REFUSED           │
└──────────────────┬───────────────────┘
                   ▼
┌──────────────────────────────────────┐
│      UADead-BIB IR (Unified)         │
└──────────────────┬───────────────────┘
                   ▼
┌──────────────────────────────────────┐
│  🚀 Simulated Execution (v5.0)       │
│  Shows final variable state          │
└──────────────────┬───────────────────┘
                   ▼
┌──────────────────────────────────────┐
│      ISA Compiler (x86-64)           │
└──────────────────┬───────────────────┘
                   ▼
            Binary (.exe/.elf)
```

## UB Detector — 35 Checks

UADead-BIB **NO COMPILA CÓDIGO CON UNDEFINED BEHAVIOR**.

| Severidad | Checks |
|-----------|--------|
| **ERROR** | RangeViolation, ConstraintError, NullAccessDereference, IndexOutOfBounds, IntegerOverflow, DivisionByZero, TypeMismatch, UninitializedVariable, AliasViolation, ConstantModification, UnreachableCode, MissingReturn, PreconditionViolation, PostconditionViolation, InvariantViolation, RaceCondition, ImplicitMutation |
| **FATAL** | CircularElaboration, StorageError, StackOverflow |
| **WARNING** | UnusedVariable, OverlappingParameters, EmptyBody, PartialInitialization, DeadlockPotential |
| **INFO** | Type_Invariant registered, Default_Initial_Condition registered |

## Interoperabilidad Ada ↔ C

### Ada exportando a C

```ada
procedure Ada_Hello
  with Export, Convention => C, External_Name => "ada_hello"
is
begin
   null;
end Ada_Hello;
```

### C llamando Ada

```c
extern void ada_hello(void);
extern int ada_add(int x, int y);

int main(void) {
    ada_hello();
    int result = ada_add(40, 2);
    return 0;
}
```

## Test Suite

```
Test_Ada/
├── 01_basico/          ← Programas básicos Ada
│   ├── test_hello.ada
│   └── test_ada_canon.ada       (19 features Ada)
├── 02_avanzado/        ← Generics, tasking, protected
│   └── test_ada_v3_full.ada
├── 03_interop/         ← Interoperabilidad Ada ↔ C
│   ├── test_ada_exports.ada
│   ├── test_c_calls_ada.c
│   └── test_mixed.ada
└── 04_ub/              ← Tests de UB (deben ser RECHAZADOS)
    ├── test_01_division_by_zero.ada
    ├── test_02_uninitialized_variable.ada
    ├── ... (10 tests)
    └── test_10_clean_code.ada
```

**Resultado: 16/16 tests — ALL TESTS PASSED** ✅

## Estructura del Proyecto

```
UADead-BIB/
├── src/rust/
│   ├── main.rs                 # CLI v5.0 con colores ANSI
│   ├── lib.rs                  # Biblioteca
│   ├── frontend/
│   │   ├── ada/                # Frontend Ada completo
│   │   │   ├── ada_lexer.rs        73 keywords, literals, operators
│   │   │   ├── ada_parser.rs       Full Ada 2012 parser
│   │   │   ├── ada_ast.rs          Complete AST types
│   │   │   ├── ada_to_ir.rs        Ada → IR conversion
│   │   │   ├── ada_ub_detector.rs  35 UB checks, ultra-strict
│   │   │   └── ada_interop.rs      pragma Import/Export
│   │   ├── c/                  # Frontend C completo
│   │   └── types.rs            # Sistema de tipos unificado
│   ├── middle/
│   │   ├── ir/                 # Representación intermedia SSA
│   │   ├── ub_detector/        # Detector UB para C
│   │   └── passes/             # Optimizaciones
│   ├── backend/
│   │   ├── cpu/                # Codegen x86-64
│   │   └── gpu/                # GPU compute pipeline
│   ├── isa/                    # Compilador ISA
│   └── stdlib/                 # Bibliotecas estándar Ada + C
├── Test_Ada/                   # Suite de tests organizada
├── docs/
│   └── ADA_STANDARD_STATUS.md  # Estado de implementación Ada
├── Cargo.toml
├── TECHNE_LICENSE_v1.0.license # Licencia Techne
└── README.md
```

## Roadmap

### v1.0 ✅ Frontend básico

- [x] Frontend Ada (lexer, parser, AST, IR)
- [x] Frontend C (lexer, parser, AST, IR)
- [x] UB Detector Ada (15 tipos) + C (21 tipos)
- [x] Biblioteca estándar Ada + C
- [x] pragma Import/Export, Interfaces.C

### v2.0 ✅ Interoperabilidad

- [x] Compilación mixta Ada+C
- [x] Interoperabilidad bidireccional
- [x] PE/ELF output

### v3.0 ✅ Ada 2012 completo

- [x] Generics (packages, subprograms, instantiation)
- [x] Tasking (task types, protected types, entries)
- [x] Exception handling completo
- [x] Expression functions, quantified/conditional expressions
- [x] UB Detector ultra-strict (35 checks)

### v4.0 ✅ Type_Invariant + CLI mejorado

- [x] Type_Invariant, aspects en type declarations
- [x] CLI con banner ASCII, colores ANSI, timing
- [x] UB Detector integrado en pipeline (bloquea compilación)

### v5.0 ✅ Ejecución simulada + Test suite

- [x] `simulate_execution()` — interpreta IR, muestra estado final
- [x] `--run-all` — ejecuta tests recursivamente
- [x] Default_Initial_Condition aspect
- [x] Boolean aspects (Export, Inline, Atomic)
- [x] Deep Type_Invariant verification con registry
- [x] Test suite organizada: `Test_Ada/` con 4 categorías
- [x] 16/16 tests pasan (ALL TESTS PASSED)

## Licencia

**Techne License v1.0** — τέχνη — "el arte de crear con maestría"

```
Copyright (C) 2026 Eddi Andree Salazar Matos
Lima, República del Perú
eddi.salazar.dev@gmail.com
github.com/AndreeSalazar
```

| Uso | Costo |
|-----|-------|
| Personal, estudiante, open source, ONG | **GRATIS** |
| Startup < $1M/año | **GRATIS** |
| Empresa > $1M usando este software | **10% royalty** sobre revenue atribuible |

Ver `TECHNE_LICENSE_v1.0.license` para términos completos.

```
"El arte pertenece al artesano.
 Su uso da frutos que deben compartirse."
                — Techne License v1.0
```

---

**UADead-BIB v5.0** — *Binary Is Binary* 💀🦈🇵🇪

*Powered by UADead-BIB — Created by Eddi Andree Salazar Matos — Lima, Perú*

*Licensed under Techne License v1.0 — © 2026*
