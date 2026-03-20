-- ═══════════════════════════════════════════════════════════════
-- UB Test 05: Null Access / Uninitialized Pointer Use
-- Expected: UninitializedVariable ERROR — compilation REFUSED
-- ═══════════════════════════════════════════════════════════════

procedure Test_Null_Deref is
   type Int_Ptr is access Integer;
   P : Int_Ptr := null;
   V : Integer := 0;
   W : Integer;
begin
   -- Using uninitialized variable (simulates null deref danger)
   V := W + 1;
end Test_Null_Deref;
