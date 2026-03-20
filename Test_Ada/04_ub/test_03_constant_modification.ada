-- ═══════════════════════════════════════════════════════════════
-- UB Test 03: Constant Modification
-- Expected: ConstantModification ERROR — compilation REFUSED
-- ═══════════════════════════════════════════════════════════════

procedure Test_Constant_Mod is
   Pi : constant Float := 3.14159;
   Max : constant Integer := 100;
   Result : Integer := 0;
begin
   -- Attempt to modify a constant
   Pi := 3.0;
   Max := 200;
   
   Result := Max + 1;
end Test_Constant_Mod;
