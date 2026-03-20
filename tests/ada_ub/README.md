# UADead-BIB Ada UB Test Suite

## Philosophy

**UADead-BIB NO COMPILA CÓDIGO CON UNDEFINED BEHAVIOR.**

UB NO EXISTE en UADead-BIB. Si el UB Detector encuentra UB, la compilación es **RECHAZADA**.

## Running Tests

```bash
# Run a single UB test
uadb --ub-test tests/ada_ub/test_01_division_by_zero.ada

# Compile (will be REFUSED if UB detected)
uadb tests/ada_ub/test_10_clean_code.ada
```

## Test Cases

| # | Test | UB Type | Expected |
|---|------|---------|----------|
| 01 | Division by zero | DivisionByZero | ERROR: REFUSED |
| 02 | Uninitialized variable | UninitializedVariable | ERROR: REFUSED |
| 03 | Constant modification | ConstantModification | ERROR: REFUSED |
| 04 | Range violation | RangeViolation | ERROR: REFUSED |
| 05 | Null dereference | NullAccessDereference | WARNING |
| 06 | Loop var modification | ConstantModification | ERROR: REFUSED |
| 07 | In param modification | ConstantModification | ERROR: REFUSED |
| 08 | Type_Invariant | InvariantViolation | INFO: registered |
| 09 | Unused variables | UnusedVariable | WARNING |
| 10 | Clean code | None | CLEAN: compiles |

## UB Detector Checks (35 types)

### Errors (compilation REFUSED)

- **RangeViolation** — value outside declared range
- **ConstraintError** — constraint violation
- **NullAccessDereference** — null pointer dereference
- **IndexOutOfBounds** — array index out of bounds
- **IntegerOverflow** — integer overflow
- **DivisionByZero** — division by zero
- **TypeMismatch** — incompatible types
- **UninitializedVariable** — reading uninitialized variable
- **AliasViolation** — strict aliasing violation
- **ConstantModification** — modifying a constant
- **UnreachableCode** — code after return statement
- **PreconditionViolation** — Pre aspect failure
- **PostconditionViolation** — Post aspect failure
- **RaceCondition** — data race detected

### Warnings (compilation proceeds)

- **UnusedVariable** — declared but never used
- **OverlappingParameters** — potential aliasing in params
- **EmptyBody** — subprogram with empty body
- **PartialInitialization** — record not fully initialized
- **DeadlockPotential** — potential deadlock in tasking

### Info

- **InvariantViolation** — Type_Invariant registered for checking
