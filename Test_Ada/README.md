# Test_Ada — UADead-BIB Test Suite v5.0

> **UADead-BIB NO COMPILA CÓDIGO CON UNDEFINED BEHAVIOR. UB NO EXISTE. 💀**

## Estructura de Tests

```
Test_Ada/
├── 01_basico/          ← Tests básicos Ada (tipos, control, expresiones)
│   ├── test_hello.ada           Programa mínimo (suma simple)
│   └── test_ada_canon.ada       Test canónico: 19 features Ada 83/95/2012
│
├── 02_avanzado/        ← Tests avanzados (generics, tasking, protected)
│   └── test_ada_v3_full.ada     Test completo v3.0: generics, tasks, protected
│
├── 03_interop/         ← Tests de interoperabilidad Ada ↔ C
│   ├── test_ada_exports.ada     Procedimientos Ada exportados a C
│   ├── test_c_calls_ada.c       Programa C que llama a Ada
│   └── test_mixed.ada           Ada con pragma Import/Export
│
└── 04_ub/              ← Tests de UB Detector (deben ser RECHAZADOS)
    ├── test_01_division_by_zero.ada
    ├── test_02_uninitialized_variable.ada
    ├── test_03_constant_modification.ada
    ├── test_04_range_violation.ada
    ├── test_05_null_dereference.ada
    ├── test_06_for_loop_const_modify.ada
    ├── test_07_in_param_modification.ada
    ├── test_08_type_invariant.ada
    ├── test_09_unused_variables.ada
    ├── test_10_clean_code.ada
    └── README.md
```

## Cómo ejecutar

```bash
# Compilar un test básico
uadb Test_Ada/01_basico/test_hello.ada

# Compilar test canónico completo
uadb Test_Ada/01_basico/test_ada_canon.ada

# Compilar test avanzado (generics, tasks)
uadb Test_Ada/02_avanzado/test_ada_v3_full.ada

# Compilar test de interop Ada→C
uadb Test_Ada/03_interop/test_ada_exports.ada

# Compilar test C→Ada
uadb cc Test_Ada/03_interop/test_c_calls_ada.c

# Ejecutar UB detector sobre un test de UB
uadb --ub-test Test_Ada/04_ub/test_01_division_by_zero.ada

# Ejecutar todos los tests
uadb --run-all Test_Ada/
```

## Resultados esperados

### 01_basico/ — Deben compilar SIN errores

| Test | Tokens | Items | Funciones IR | Status |
|------|--------|-------|--------------|--------|
| `test_hello.ada` | ~25 | 1 | 1 | ✅ CLEAN |
| `test_ada_canon.ada` | ~546 | 1 | 1 | ✅ CLEAN |

### 02_avanzado/ — Deben compilar SIN errores

| Test | Tokens | Items | Funciones IR | Status |
|------|--------|-------|--------------|--------|
| `test_ada_v3_full.ada` | ~465 | 6 | 3 | ✅ CLEAN (1 warn) |

### 03_interop/ — Deben compilar Ada y C por separado

| Test | Tipo | Status |
|------|------|--------|
| `test_ada_exports.ada` | Ada Export → C | ✅ Compila |
| `test_c_calls_ada.c` | C llama Ada | ✅ Compila |
| `test_mixed.ada` | Ada con Import | ✅ Compila |

### 04_ub/ — UB Detector debe RECHAZAR (excepto test_10)

| Test | UB Detectado | Status |
|------|-------------|--------|
| `test_01_division_by_zero.ada` | DivisionByZero | 🔴 BLOCKED |
| `test_02_uninitialized_variable.ada` | UninitializedVariable | 🔴 BLOCKED |
| `test_03_constant_modification.ada` | ConstantModification | 🔴 BLOCKED |
| `test_04_range_violation.ada` | RangeViolation | 🔴 BLOCKED |
| `test_05_null_dereference.ada` | NullAccessDereference | ⚠️ WARNING |
| `test_06_for_loop_const_modify.ada` | ConstantModification | 🔴 BLOCKED |
| `test_07_in_param_modification.ada` | ConstantModification | 🔴 BLOCKED |
| `test_08_type_invariant.ada` | InvariantViolation | ℹ️ INFO |
| `test_09_unused_variables.ada` | UnusedVariable | ⚠️ PASS w/warn |
| `test_10_clean_code.ada` | None | ✅ CLEAN |
