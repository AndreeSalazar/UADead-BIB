-- ═══════════════════════════════════════════════════════════════
-- UB Test 05: Null Access Dereference
-- Expected: NullAccessDereference WARNING — potential null ptr
-- ═══════════════════════════════════════════════════════════════

procedure Test_Null_Deref is
   type Int_Ptr is access Integer;
   P : Int_Ptr := null;
   V : Integer := 0;
begin
   -- Dereference a null pointer
   V := P.all;
end Test_Null_Deref;
