-- ═══════════════════════════════════════════════════════════════
-- UB Test 08: Aspects & Contracts (Ada 2012)
-- Expected: PASS with warnings (unused variables)
-- ═══════════════════════════════════════════════════════════════

procedure Test_Aspects is
   type Positive_Pair is record
      X : Integer;
      Y : Integer;
   end record;
   
   Pair : Positive_Pair := (X => 1, Y => 2);
   Result : Integer := 0;
   Unused_Var : Integer := 99;
begin
   Pair := (X => 10, Y => 20);
   Result := Pair.X + Pair.Y;
end Test_Aspects;
