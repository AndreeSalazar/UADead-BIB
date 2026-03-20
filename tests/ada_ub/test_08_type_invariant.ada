-- ═══════════════════════════════════════════════════════════════
-- UB Test 08: Type_Invariant Violation (Ada 2012)
-- Expected: InvariantViolation INFO — invariant registered
-- ═══════════════════════════════════════════════════════════════

procedure Test_Type_Invariant is
   type Percentage is range 0 .. 100
      with Type_Invariant => Percentage >= 0;
   
   type Positive_Pair is record
      X : Integer;
      Y : Integer;
   end record
      with Type_Invariant => Positive_Pair.X > 0;
   
   P : Percentage := 50;
   Pair : Positive_Pair := (X => 1, Y => 2);
begin
   P := 75;
   Pair := (X => 10, Y => 20);
end Test_Type_Invariant;
