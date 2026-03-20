-- ═══════════════════════════════════════════════════════════════
-- UADead-BIB v3.0 Full Ada Standard Test
-- Tests ALL implemented Ada features including v3.0 additions
-- ═══════════════════════════════════════════════════════════════

-- ════════════════════════════════════════════════════════════
-- 1. GENERIC PACKAGE
-- ════════════════════════════════════════════════════════════

generic
   type Element_Type is private;
   type Index_Type is (<>);
package Generic_Stack is
   procedure Push(Item : in Element_Type);
   function Pop return Element_Type;
   function Is_Empty return Boolean;
end Generic_Stack;

-- ════════════════════════════════════════════════════════════
-- 2. GENERIC FUNCTION
-- ════════════════════════════════════════════════════════════

generic
   type T is range <>;
   with function Compare(A : T; B : T) return Boolean;
function Generic_Max(X : T; Y : T) return T is
begin
   if Compare(X, Y) then
      return X;
   else
      return Y;
   end if;
end Generic_Max;

-- ════════════════════════════════════════════════════════════
-- 3. TASK TYPE
-- ════════════════════════════════════════════════════════════

task type Worker_Task is
   entry Start(Id : in Integer);
   entry Stop;
end Worker_Task;

task body Worker_Task is
   My_Id : Integer;
begin
   accept Start(Id : in Integer) do
      My_Id := Id;
   end Start;
   
   accept Stop do
      null;
   end Stop;
end Worker_Task;

-- ════════════════════════════════════════════════════════════
-- 4. PROTECTED TYPE
-- ════════════════════════════════════════════════════════════

protected type Shared_Counter is
   entry Increment;
   function Get_Value return Integer;
private
   Count : Integer;
end Shared_Counter;

-- ════════════════════════════════════════════════════════════
-- 5. MAIN PROCEDURE WITH EXCEPTION HANDLING
-- ════════════════════════════════════════════════════════════

procedure Test_Ada_V3_Full is

   -- Exception declarations
   Custom_Error : exception;
   Data_Error : exception;
   
   -- Named aggregates
   type Point is record
      X : Integer;
      Y : Integer;
   end record;
   
   Origin : Point := (X => 0, Y => 0);
   P1 : Point := (X => 10, Y => 20);
   
   -- Multidimensional arrays
   type Matrix is array (1 .. 3, 1 .. 3) of Integer;
   
   -- Record with defaults
   type Config is record
      Width  : Integer;
      Height : Integer;
      Depth  : Integer;
   end record;
   
   Default_Config : Config := (Width => 800, Height => 600, Depth => 32);
   
   -- Basic variables
   Counter : Integer := 0;
   Result : Integer := 0;
   Done : Boolean := False;
   
   -- Representation clause
   for Point'Size use 64;
   
begin
   -- Test named aggregates
   Origin := (X => 5, Y => 10);
   
   -- Test basic arithmetic
   Counter := Counter + 1;
   Result := P1.X * P1.Y;
   
   -- Test if/elsif/else
   if Counter > 10 then
      Result := 100;
   elsif Counter > 5 then
      Result := 50;
   else
      Result := 0;
   end if;
   
   -- Test case statement
   case Counter is
      when 0 =>
         Result := 0;
      when 1 =>
         Result := 1;
      when others =>
         Result := Counter;
   end case;
   
   -- Test while loop
   while Counter < 100 loop
      Counter := Counter + 1;
   end loop;
   
   -- Test for loop
   for I in 1 .. 10 loop
      Result := Result + I;
   end loop;
   
   -- Test simple loop with exit
   loop
      Counter := Counter - 1;
      exit when Counter = 0;
   end loop;
   
   -- Test block statement
   declare
      Local_Var : Integer := 42;
   begin
      Result := Local_Var;
   end;
   
   -- Test membership
   if Counter in 0 .. 100 then
      Done := True;
   end if;
   
   -- Test null statement
   null;
   
end Test_Ada_V3_Full;
