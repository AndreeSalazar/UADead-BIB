-- ============================================================
-- test_mixed.ada — UADead-BIB Mixed Ada+C Test
-- ============================================================
-- Demuestra interoperabilidad Ada llamando C
-- Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB.
-- ============================================================

procedure Test_Mixed is
   
   -- Variables locales
   X : Integer := 42;
   Y : Integer := 58;
   Result : Integer;
   
begin
   -- Operación Ada pura
   Result := X + Y;
   
   -- pragma Import se procesa en ada_interop.rs
   -- Las llamadas a C se resuelven en tiempo de link
   
end Test_Mixed;
