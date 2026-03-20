// ============================================================
// test_c_calls_ada.c — UADead-BIB Mixed C+Ada Test
// ============================================================
// Demuestra interoperabilidad C llamando Ada
// Sin GCC. Sin Clang. Sin LLVM. Solo UADead-BIB.
// ============================================================

#include <stdio.h>

// Declarar procedimiento Ada exportado
// En Ada: procedure Ada_Hello with Export, Convention => C;
extern void ada_hello(void);

// Declarar función Ada exportada
// En Ada: function Ada_Add(X, Y : Integer) return Integer
//         with Export, Convention => C;
extern int ada_add(int x, int y);

int main(void) {
    printf("C: Calling Ada procedure...\n");
    
    // Llamar procedimiento Ada desde C
    ada_hello();
    
    // Llamar función Ada desde C
    int result = ada_add(40, 2);
    printf("C: Ada returned %d\n", result);
    
    return 0;
}
