-- ═══════════════════════════════════════════════════════════════
-- UB Test 02: Uninitialized Variable Access
-- Expected: UninitializedVariable ERROR — compilation REFUSED
-- ═══════════════════════════════════════════════════════════════

procedure Test_Uninitialized is
   X : Integer;
   Y : Integer;
   Z : Integer := 0;
begin
   -- Reading uninitialized variable
   Z := X + 1;
   
   -- Using uninitialized in condition
   if Y > 0 then
      Z := 10;
   end if;
end Test_Uninitialized;
