-- ═══════════════════════════════════════════════════════════════
-- UB Test 01: Division By Zero
-- Expected: DivisionByZero ERROR — compilation REFUSED
-- ═══════════════════════════════════════════════════════════════

procedure Test_Division_By_Zero is
   X : Integer := 42;
   Y : Integer := 0;
   Z : Integer := 0;
begin
   -- Direct division by zero literal
   Z := X / 0;
   
   -- Division by zero variable
   Z := X / Y;
   
   -- Modulo by zero
   Z := X mod 0;
   
   -- Remainder by zero
   Z := X rem 0;
end Test_Division_By_Zero;
