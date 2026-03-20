-- ═══════════════════════════════════════════════════════════════
-- UB Test 09: Unused Variables
-- Expected: UnusedVariable WARNING — variable declared but unused
-- ═══════════════════════════════════════════════════════════════

procedure Test_Unused_Vars is
   Used : Integer := 0;
   Unused1 : Integer := 42;
   Unused2 : Float := 3.14;
   Unused3 : Boolean := True;
begin
   Used := Used + 1;
end Test_Unused_Vars;
