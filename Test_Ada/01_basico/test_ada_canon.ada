-- ============================================================
-- test_ada_canon.ada — UADead-BIB Ada Canonical Test
-- ============================================================
-- Tests all major Ada language features
-- Ada 83/95/2012 standard compliance verification
-- ============================================================

procedure Test_Ada_Canon is

   -- ════════════════════════════════════════════════════════════
   -- 1. BASIC TYPES
   -- ════════════════════════════════════════════════════════════
   
   -- Integer types
   I : Integer := 42;
   N : Natural := 0;
   P : Positive := 1;
   
   -- Floating point
   F : Float := 3.14;
   
   -- Boolean
   B : Boolean := True;
   
   -- Character
   C : Character := 'A';
   
   -- ════════════════════════════════════════════════════════════
   -- 2. RANGE TYPES (Ada's killer feature)
   -- ════════════════════════════════════════════════════════════
   
   type Day_Number is range 1 .. 31;
   type Month_Number is range 1 .. 12;
   type Year_Number is range 1900 .. 2100;
   
   Today_Day : Day_Number := 15;
   Today_Month : Month_Number := 6;
   Today_Year : Year_Number := 2024;
   
   -- ════════════════════════════════════════════════════════════
   -- 3. MODULAR TYPES
   -- ════════════════════════════════════════════════════════════
   
   type Byte is mod 256;
   type Word is mod 65536;
   
   My_Byte : Byte := 255;
   
   -- ════════════════════════════════════════════════════════════
   -- 4. RECORD TYPES
   -- ════════════════════════════════════════════════════════════
   
   type Point is record
      X : Integer;
      Y : Integer;
   end record;
   
   type Date is record
      Day   : Day_Number;
      Month : Month_Number;
      Year  : Year_Number;
   end record;
   
   Origin : Point := (X => 0, Y => 0);
   Birthday : Date := (Day => 1, Month => 1, Year => 2000);
   
   -- ════════════════════════════════════════════════════════════
   -- 5. ARRAY TYPES
   -- ════════════════════════════════════════════════════════════
   
   type Int_Array is array (Integer range <>) of Integer;
   
   -- ════════════════════════════════════════════════════════════
   -- 6. ACCESS TYPES (Pointers)
   -- ════════════════════════════════════════════════════════════
   
   type Int_Ptr is access Integer;
   type Point_Ptr is access Point;
   
   Ptr : Int_Ptr := null;
   
   -- ════════════════════════════════════════════════════════════
   -- 7. CONSTANTS
   -- ════════════════════════════════════════════════════════════
   
   Pi : constant := 3.14159265358979;
   Max_Size : constant := 1000;
   
   -- ════════════════════════════════════════════════════════════
   -- 8. LOCAL VARIABLES
   -- ════════════════════════════════════════════════════════════
   
   X : Integer := 10;
   Y : Integer := 20;
   Result : Integer;
   Sum : Integer := 0;
   
begin

   -- ════════════════════════════════════════════════════════════
   -- 9. ARITHMETIC OPERATIONS
   -- ════════════════════════════════════════════════════════════
   
   Result := X + Y;           -- Addition
   Result := X - Y;           -- Subtraction
   Result := X * Y;           -- Multiplication
   Result := X / Y;           -- Division
   Result := X mod Y;         -- Modulo
   Result := X rem Y;         -- Remainder
   Result := X ** 2;          -- Exponentiation
   Result := abs(-42);        -- Absolute value
   
   -- ════════════════════════════════════════════════════════════
   -- 10. COMPARISON OPERATIONS
   -- ════════════════════════════════════════════════════════════
   
   B := X = Y;                -- Equal
   B := X /= Y;               -- Not equal
   B := X < Y;                -- Less than
   B := X <= Y;               -- Less or equal
   B := X > Y;                -- Greater than
   B := X >= Y;               -- Greater or equal
   
   -- ════════════════════════════════════════════════════════════
   -- 11. LOGICAL OPERATIONS
   -- ════════════════════════════════════════════════════════════
   
   B := True and False;       -- Logical AND
   B := True or False;        -- Logical OR
   B := True xor False;       -- Logical XOR
   B := not True;             -- Logical NOT
   B := True and then False;  -- Short-circuit AND
   B := True or else False;   -- Short-circuit OR
   
   -- ════════════════════════════════════════════════════════════
   -- 12. IF STATEMENT
   -- ════════════════════════════════════════════════════════════
   
   if X > Y then
      Result := X;
   elsif X < Y then
      Result := Y;
   else
      Result := 0;
   end if;
   
   -- ════════════════════════════════════════════════════════════
   -- 13. CASE STATEMENT
   -- ════════════════════════════════════════════════════════════
   
   case Today_Month is
      when 1 | 3 | 5 | 7 | 8 | 10 | 12 =>
         Result := 31;
      when 4 | 6 | 9 | 11 =>
         Result := 30;
      when 2 =>
         Result := 28;
      when others =>
         Result := 0;
   end case;
   
   -- ════════════════════════════════════════════════════════════
   -- 14. WHILE LOOP
   -- ════════════════════════════════════════════════════════════
   
   Sum := 0;
   X := 1;
   while X <= 10 loop
      Sum := Sum + X;
      X := X + 1;
   end loop;
   
   -- ════════════════════════════════════════════════════════════
   -- 15. FOR LOOP
   -- ════════════════════════════════════════════════════════════
   
   Sum := 0;
   for I in 1 .. 10 loop
      Sum := Sum + I;
   end loop;
   
   -- Reverse for loop
   for I in reverse 1 .. 10 loop
      Sum := Sum - I;
   end loop;
   
   -- ════════════════════════════════════════════════════════════
   -- 16. SIMPLE LOOP WITH EXIT
   -- ════════════════════════════════════════════════════════════
   
   X := 0;
   loop
      X := X + 1;
      exit when X >= 10;
   end loop;
   
   -- ════════════════════════════════════════════════════════════
   -- 17. BLOCK STATEMENT
   -- ════════════════════════════════════════════════════════════
   
   declare
      Local_Var : Integer := 100;
   begin
      Result := Local_Var * 2;
   end;
   
   -- ════════════════════════════════════════════════════════════
   -- 18. MEMBERSHIP TEST
   -- ════════════════════════════════════════════════════════════
   
   B := X in 1 .. 100;
   
   -- ════════════════════════════════════════════════════════════
   -- 19. NULL STATEMENT
   -- ════════════════════════════════════════════════════════════
   
   null;
   
end Test_Ada_Canon;
