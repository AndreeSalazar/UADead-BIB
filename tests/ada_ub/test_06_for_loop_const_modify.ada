-- ═══════════════════════════════════════════════════════════════
-- UB Test 06: For Loop Variable Modification
-- Expected: ConstantModification ERROR — loop var is constant
-- ═══════════════════════════════════════════════════════════════

procedure Test_Loop_Var_Mod is
   Sum : Integer := 0;
begin
   for I in 1 .. 10 loop
      -- Loop variable I is implicitly constant in Ada
      I := I + 1;
      Sum := Sum + I;
   end loop;
end Test_Loop_Var_Mod;
