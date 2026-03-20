-- ═══════════════════════════════════════════════════════════════
-- UB Test 10: Clean Code — No Violations
-- Expected: CLEAN — 0 violations, compilation succeeds
-- ═══════════════════════════════════════════════════════════════

procedure Test_Clean_Code is
   X : Integer := 10;
   Y : Integer := 20;
   Z : Integer := 0;
begin
   Z := X + Y;
   
   if Z > 0 then
      Z := Z * 2;
   else
      Z := 0;
   end if;
   
   for I in 1 .. 10 loop
      Z := Z + I;
   end loop;
   
   while Z > 100 loop
      Z := Z - 10;
   end loop;
end Test_Clean_Code;
