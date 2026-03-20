-- ═══════════════════════════════════════════════════════════════
-- UB Test 04: Range Violation (Constraint_Error)
-- Expected: RangeViolation ERROR — compilation REFUSED
-- ═══════════════════════════════════════════════════════════════

procedure Test_Range_Violation is
   N : Natural := 0;
   P : Positive := 1;
   Result : Integer := 0;
begin
   -- Natural cannot be negative
   N := -5;
   
   -- Positive must be >= 1
   P := 0;
   
   Result := N + P;
end Test_Range_Violation;
