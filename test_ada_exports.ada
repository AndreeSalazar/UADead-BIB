-- ============================================================
-- test_ada_exports.ada — Ada procedures exported for C
-- ============================================================
-- Companion file for test_c_calls_ada.c
-- Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB.
-- ============================================================

procedure Ada_Hello
  with Export, Convention => C, External_Name => "ada_hello"
is
begin
   -- Este procedimiento es llamado desde C
   null;
end Ada_Hello;

function Ada_Add(X : Integer; Y : Integer) return Integer
  with Export, Convention => C, External_Name => "ada_add"
is
begin
   return X + Y;
end Ada_Add;
