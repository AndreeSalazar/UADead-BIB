// ============================================================
// Ada.Text_IO — UADead-BIB Implementation
// ============================================================
// Standard text I/O package for Ada
// Sin GNAT. Sin runtime externo. Solo UADead-BIB.
// ============================================================

/// Ada.Text_IO package specification
pub const ADA_TEXT_IO: &str = r#"
-- Ada.Text_IO (UADead-BIB implementation)
-- Standard text input/output operations
package Ada.Text_IO is

   type File_Type is limited private;
   type File_Mode is (In_File, Out_File, Append_File);
   
   type Count is range 0 .. Integer'Last;
   subtype Positive_Count is Count range 1 .. Count'Last;
   Unbounded : constant Count := 0;
   
   subtype Field is Integer range 0 .. 255;
   subtype Number_Base is Integer range 2 .. 16;
   
   type Type_Set is (Lower_Case, Upper_Case, Mixed_Case);
   
   -- File Management
   procedure Create (File : in out File_Type;
                     Mode : in File_Mode := Out_File;
                     Name : in String := "";
                     Form : in String := "");
   
   procedure Open (File : in Out File_Type;
                   Mode : in File_Mode;
                   Name : in String;
                   Form : in String := "");
   
   procedure Close (File : in Out File_Type);
   procedure Delete (File : in Out File_Type);
   procedure Reset (File : in Out File_Type; Mode : in File_Mode);
   procedure Reset (File : in Out File_Type);
   
   function Mode (File : in File_Type) return File_Mode;
   function Name (File : in File_Type) return String;
   function Form (File : in File_Type) return String;
   function Is_Open (File : in File_Type) return Boolean;
   
   -- Control of default input and output files
   procedure Set_Input (File : in File_Type);
   procedure Set_Output (File : in File_Type);
   procedure Set_Error (File : in File_Type);
   
   function Standard_Input return File_Type;
   function Standard_Output return File_Type;
   function Standard_Error return File_Type;
   
   function Current_Input return File_Type;
   function Current_Output return File_Type;
   function Current_Error return File_Type;
   
   -- Column, Line, and Page Control
   procedure New_Line (File : in File_Type; Spacing : in Positive_Count := 1);
   procedure New_Line (Spacing : in Positive_Count := 1);
   
   procedure Skip_Line (File : in File_Type; Spacing : in Positive_Count := 1);
   procedure Skip_Line (Spacing : in Positive_Count := 1);
   
   function End_Of_Line (File : in File_Type) return Boolean;
   function End_Of_Line return Boolean;
   
   procedure New_Page (File : in File_Type);
   procedure New_Page;
   
   procedure Skip_Page (File : in File_Type);
   procedure Skip_Page;
   
   function End_Of_Page (File : in File_Type) return Boolean;
   function End_Of_Page return Boolean;
   
   function End_Of_File (File : in File_Type) return Boolean;
   function End_Of_File return Boolean;
   
   procedure Set_Col (File : in File_Type; To : in Positive_Count);
   procedure Set_Col (To : in Positive_Count);
   procedure Set_Line (File : in File_Type; To : in Positive_Count);
   procedure Set_Line (To : in Positive_Count);
   
   function Col (File : in File_Type) return Positive_Count;
   function Col return Positive_Count;
   function Line (File : in File_Type) return Positive_Count;
   function Line return Positive_Count;
   function Page (File : in File_Type) return Positive_Count;
   function Page return Positive_Count;
   
   -- Character Input-Output
   procedure Get (File : in File_Type; Item : out Character);
   procedure Get (Item : out Character);
   procedure Put (File : in File_Type; Item : in Character);
   procedure Put (Item : in Character);
   
   procedure Look_Ahead (File : in File_Type;
                         Item : out Character;
                         End_Of_Line : out Boolean);
   procedure Look_Ahead (Item : out Character;
                         End_Of_Line : out Boolean);
   
   procedure Get_Immediate (File : in File_Type; Item : out Character);
   procedure Get_Immediate (Item : out Character);
   procedure Get_Immediate (File : in File_Type;
                            Item : out Character;
                            Available : out Boolean);
   procedure Get_Immediate (Item : out Character;
                            Available : out Boolean);
   
   -- String Input-Output
   procedure Get (File : in File_Type; Item : out String);
   procedure Get (Item : out String);
   procedure Put (File : in File_Type; Item : in String);
   procedure Put (Item : in String);
   
   procedure Get_Line (File : in File_Type;
                       Item : out String;
                       Last : out Natural);
   procedure Get_Line (Item : out String; Last : out Natural);
   
   function Get_Line (File : in File_Type) return String;
   function Get_Line return String;
   
   procedure Put_Line (File : in File_Type; Item : in String);
   procedure Put_Line (Item : in String);
   
   -- Exceptions
   Status_Error : exception;
   Mode_Error   : exception;
   Name_Error   : exception;
   Use_Error    : exception;
   Device_Error : exception;
   End_Error    : exception;
   Data_Error   : exception;
   Layout_Error : exception;
   
private
   type File_Type is record
      Handle : Integer := -1;
      Mode   : File_Mode := In_File;
      Name   : access String;
   end record;
end Ada.Text_IO;
"#;

/// Ada.Integer_Text_IO package specification
pub const ADA_INTEGER_TEXT_IO: &str = r#"
-- Ada.Integer_Text_IO (UADead-BIB implementation)
-- Integer I/O operations
with Ada.Text_IO;
package Ada.Integer_Text_IO is new Ada.Text_IO.Integer_IO (Integer);
"#;

/// Ada.Float_Text_IO package specification
pub const ADA_FLOAT_TEXT_IO: &str = r#"
-- Ada.Float_Text_IO (UADead-BIB implementation)
-- Float I/O operations
with Ada.Text_IO;
package Ada.Float_Text_IO is new Ada.Text_IO.Float_IO (Float);
"#;

/// Generic Integer_IO specification (part of Text_IO)
pub const ADA_TEXT_IO_INTEGER_IO: &str = r#"
-- Ada.Text_IO.Integer_IO generic package
generic
   type Num is range <>;
package Ada.Text_IO.Integer_IO is
   Default_Width : Field := Num'Width;
   Default_Base  : Number_Base := 10;
   
   procedure Get (File : in File_Type;
                  Item : out Num;
                  Width : in Field := 0);
   procedure Get (Item : out Num; Width : in Field := 0);
   
   procedure Put (File : in File_Type;
                  Item : in Num;
                  Width : in Field := Default_Width;
                  Base : in Number_Base := Default_Base);
   procedure Put (Item : in Num;
                  Width : in Field := Default_Width;
                  Base : in Number_Base := Default_Base);
   
   procedure Get (From : in String;
                  Item : out Num;
                  Last : out Positive);
   procedure Put (To : out String;
                  Item : in Num;
                  Base : in Number_Base := Default_Base);
end Ada.Text_IO.Integer_IO;
"#;

/// Generic Float_IO specification (part of Text_IO)
pub const ADA_TEXT_IO_FLOAT_IO: &str = r#"
-- Ada.Text_IO.Float_IO generic package
generic
   type Num is digits <>;
package Ada.Text_IO.Float_IO is
   Default_Fore : Field := 2;
   Default_Aft  : Field := Num'Digits - 1;
   Default_Exp  : Field := 3;
   
   procedure Get (File : in File_Type;
                  Item : out Num;
                  Width : in Field := 0);
   procedure Get (Item : out Num; Width : in Field := 0);
   
   procedure Put (File : in File_Type;
                  Item : in Num;
                  Fore : in Field := Default_Fore;
                  Aft : in Field := Default_Aft;
                  Exp : in Field := Default_Exp);
   procedure Put (Item : in Num;
                  Fore : in Field := Default_Fore;
                  Aft : in Field := Default_Aft;
                  Exp : in Field := Default_Exp);
   
   procedure Get (From : in String;
                  Item : out Num;
                  Last : out Positive);
   procedure Put (To : out String;
                  Item : in Num;
                  Aft : in Field := Default_Aft;
                  Exp : in Field := Default_Exp);
end Ada.Text_IO.Float_IO;
"#;
