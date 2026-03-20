# UADead-BIB v2.0

## Ada + C Native Compiler

**Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB.** 💀🦈🇵🇪

```
┌─────────────────────────────────────────────────────────────┐
│  UADead-BIB — Universal Ada Dead Binary Is Binary           │
│  Compilador nativo Ada + C → x86-64 Machine Code            │
│  100% self-sufficient — Sin dependencias externas           │
└─────────────────────────────────────────────────────────────┘
```

## Características

### Lenguajes Soportados
- **Ada 83/95/2012** — Soporte completo del estándar
- **C99/C11** — Frontend C completo con stdlib integrada
- **Interoperabilidad bidireccional** — Ada ↔ C en el mismo binario

### Filosofía
- **Sin runtime externo** — Todo compilado estáticamente
- **Sin GC** — Control total de memoria
- **UB imposible en Ada** — Detector estricto de Undefined Behavior
- **C ABI como puente universal** — Interoperabilidad perfecta
- **Binary Is Binary** — Output directo a PE/ELF

## Instalación

```bash
# Clonar repositorio
git clone https://github.com/user/UADead-BIB.git
cd UADead-BIB

# Compilar
cargo build --release

# El binario está en target/release/uadb
```

## Uso

### Compilar Ada
```bash
# Usando extensión .ada (recomendado)
uadb hello.ada

# También soporta .adb y .ads
uadb hello.adb
```

### Compilar C
```bash
uadb cc hello.c
```

### Auto-detección
```bash
# El compilador detecta el lenguaje por extensión
uadb archivo.ada    # → Ada
uadb archivo.c      # → C
```

## Interoperabilidad Ada-C

### Ada llamando C
```ada
-- hello_ada.ada
with Interfaces.C;
use Interfaces.C;

procedure Hello_Ada is
   -- Importar función C
   procedure C_Puts(S : chars_ptr)
     with Import, Convention => C, External_Name => "puts";
   
   Msg : constant chars_ptr := New_String("Hello from Ada!");
begin
   C_Puts(Msg);
end Hello_Ada;
```

### C llamando Ada
```c
// main.c
// Declarar función Ada exportada
extern void ada_procedure(void);

int main() {
    ada_procedure();  // Llama a Ada
    return 0;
}
```

```ada
-- ada_proc.ada
procedure Ada_Procedure
  with Export, Convention => C, External_Name => "ada_procedure"
is
begin
   -- código Ada
   null;
end Ada_Procedure;
```

## Arquitectura

```
┌──────────────────────────────────────────────────────────────┐
│                      UADead-BIB Pipeline                     │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│  Ada Source (.ada)          C Source (.c)                    │
│       │                          │                           │
│       ▼                          ▼                           │
│  ┌─────────┐                ┌─────────┐                      │
│  │AdaLexer │                │ CLexer  │                      │
│  └────┬────┘                └────┬────┘                      │
│       ▼                          ▼                           │
│  ┌─────────┐                ┌─────────┐                      │
│  │AdaParser│                │ CParser │                      │
│  └────┬────┘                └────┬────┘                      │
│       ▼                          ▼                           │
│  ┌─────────┐                ┌─────────┐                      │
│  │ AdaAST  │                │  CAST   │                      │
│  └────┬────┘                └────┬────┘                      │
│       │                          │                           │
│       ▼                          ▼                           │
│  ┌──────────────────────────────────────┐                    │
│  │         UB Detector (Strict)         │                    │
│  │   Ada: 15 tipos | C: 21 tipos        │                    │
│  └──────────────────┬───────────────────┘                    │
│                     ▼                                        │
│  ┌──────────────────────────────────────┐                    │
│  │      UADead-BIB IR (Unified)         │                    │
│  └──────────────────┬───────────────────┘                    │
│                     ▼                                        │
│  ┌──────────────────────────────────────┐                    │
│  │         ISA Compiler (x86-64)        │                    │
│  └──────────────────┬───────────────────┘                    │
│                     ▼                                        │
│  ┌──────────────────────────────────────┐                    │
│  │      PE/ELF Generator                │                    │
│  └──────────────────┬───────────────────┘                    │
│                     ▼                                        │
│              Binary Output (.exe/.elf)                       │
│                                                              │
└──────────────────────────────────────────────────────────────┘
```

## UB Detector

### Ada (Modo Estricto)
El detector Ada es **más estricto** que C porque Ada está diseñado para eliminar UB:

| Violación | Descripción |
|-----------|-------------|
| `RangeViolation` | Valor fuera de rango declarado |
| `ConstraintError` | Violación de constraint |
| `NullAccessDereference` | Dereferencia de puntero nulo |
| `IndexOutOfBounds` | Índice fuera de límites |
| `IntegerOverflow` | Desbordamiento de entero |
| `DivisionByZero` | División por cero |
| `UninitializedVariable` | Variable no inicializada |
| `TypeMismatch` | Incompatibilidad de tipos |
| `ConstantModification` | Modificación de constante |
| `ImplicitMutation` | Mutación implícita (prohibida) |
| `AliasViolation` | Violación de aliasing |
| `PreconditionViolation` | Fallo de Pre (Ada 2012) |
| `PostconditionViolation` | Fallo de Post (Ada 2012) |
| `ElaborationError` | Error de elaboración |
| `AccessibilityViolation` | Violación de accesibilidad |

### C (21 tipos de UB)
- NullPointerDereference, UseAfterFree, DoubleFree
- ArrayOutOfBounds, IntegerOverflow, DivisionByZero
- UninitializedVariable, TypeConfusion, DataRace
- Y más...

## Biblioteca Estándar

### Ada Standard Library (Integrada)
```ada
with Ada.Text_IO;           -- I/O de texto
with Ada.Strings.Unbounded; -- Strings dinámicos
with Ada.Numerics;          -- Funciones matemáticas
with Ada.Calendar;          -- Fecha y hora
with Ada.Exceptions;        -- Manejo de excepciones
with Interfaces.C;          -- Interoperabilidad C
with System;                -- Acceso bajo nivel
```

### C Standard Library (Integrada)
```c
#include <stdio.h>    // printf, puts, etc.
#include <stdlib.h>   // malloc, free, exit
#include <string.h>   // strlen, strcpy, memcpy
#include <math.h>     // sin, cos, sqrt
// + 50 headers más
```

## Estructura del Proyecto

```
UADead-BIB/
├── src/rust/
│   ├── frontend/
│   │   ├── ada/           # Frontend Ada completo
│   │   │   ├── ada_lexer.rs
│   │   │   ├── ada_parser.rs
│   │   │   ├── ada_ast.rs
│   │   │   ├── ada_types.rs
│   │   │   ├── ada_to_ir.rs
│   │   │   ├── ada_ub_detector.rs
│   │   │   └── ada_interop.rs
│   │   ├── c/             # Frontend C completo
│   │   │   ├── c_lexer.rs
│   │   │   ├── c_parser.rs
│   │   │   ├── c_ast.rs
│   │   │   └── c_to_ir.rs
│   │   └── types.rs       # Sistema de tipos unificado
│   ├── middle/
│   │   ├── ir/            # Representación intermedia
│   │   ├── ub_detector/   # Detector UB para C
│   │   └── passes/        # Optimizaciones
│   ├── backend/
│   │   ├── pe.rs          # Generador PE (Windows)
│   │   ├── elf.rs         # Generador ELF (Linux)
│   │   └── cpu/           # Codegen x86-64
│   ├── isa/               # Compilador ISA
│   ├── stdlib/            # Bibliotecas estándar
│   │   ├── ada/           # Ada stdlib
│   │   └── c/             # C stdlib
│   ├── main.rs            # CLI
│   └── lib.rs             # Biblioteca
├── Cargo.toml
├── README.md
└── .gitignore
```

## Roadmap

### v1.0 ✅ Completado
- [x] Frontend Ada (lexer, parser, AST, IR)
- [x] Frontend C (lexer, parser, AST, IR)
- [x] UB Detector Ada (15 tipos)
- [x] UB Detector C (21 tipos)
- [x] Biblioteca estándar Ada
- [x] Biblioteca estándar C
- [x] pragma Import/Export
- [x] Interfaces.C

### v2.0 🎯 En Progreso
- [x] Compilación mixta Ada+C
- [x] Interoperabilidad bidireccional
- [ ] Mismo binario PE/ELF output
- [ ] UB detector para código mixto
- [ ] Tests de integración mixtos

### v3.0 📋 Futuro
- [ ] Optimizaciones avanzadas
- [ ] Soporte ARM64
- [ ] Debug info (DWARF)
- [ ] Tasking Ada (concurrencia)

## Contribuir

```bash
# Fork y clone
git clone https://github.com/tu-usuario/UADead-BIB.git

# Crear branch
git checkout -b feature/mi-mejora

# Hacer cambios y commit
git commit -m "feat: descripción"

# Push y PR
git push origin feature/mi-mejora
```

## Licencia

MIT License — Libre para uso comercial y personal.

---

**UADead-BIB** — *Binary Is Binary* 💀🦈🇵🇪

*Sin GNAT. Sin GCC. Sin LLVM. Solo código puro.*
