-- ═══════════════════════════════════════════════════════════════
-- UB Test 07: In Parameter Modification
-- Expected: ConstantModification ERROR — in param is read-only
-- ═══════════════════════════════════════════════════════════════

procedure Test_In_Param_Mod(X : in Integer; Y : in out Integer) is
begin
   -- Attempt to modify an 'in' parameter (read-only)
   X := X + 1;
   
   -- This is fine: in out parameter
   Y := Y + 1;
end Test_In_Param_Mod;
