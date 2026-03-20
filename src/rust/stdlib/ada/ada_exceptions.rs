// ============================================================
// Ada.Exceptions — UADead-BIB Implementation
// ============================================================
// Exception handling for Ada
// Sin GNAT. Sin runtime externo. Solo UADead-BIB.
// ============================================================

/// Ada.Exceptions package specification
pub const ADA_EXCEPTIONS: &str = r#"
-- Ada.Exceptions (UADead-BIB implementation)
-- Exception handling operations
package Ada.Exceptions is
   pragma Preelaborate;
   
   type Exception_Id is private;
   pragma Preelaborable_Initialization (Exception_Id);
   
   Null_Id : constant Exception_Id;
   
   function Exception_Name (Id : Exception_Id) return String;
   function Wide_Exception_Name (Id : Exception_Id) return Wide_String;
   function Wide_Wide_Exception_Name (Id : Exception_Id) return Wide_Wide_String;
   
   type Exception_Occurrence is limited private;
   pragma Preelaborable_Initialization (Exception_Occurrence);
   
   type Exception_Occurrence_Access is access all Exception_Occurrence;
   
   Null_Occurrence : constant Exception_Occurrence;
   
   procedure Raise_Exception (E : in Exception_Id;
                              Message : in String := "");
   pragma No_Return (Raise_Exception);
   
   function Exception_Message (X : Exception_Occurrence) return String;
   
   procedure Reraise_Occurrence (X : in Exception_Occurrence);
   pragma No_Return (Reraise_Occurrence);
   
   function Exception_Identity (X : Exception_Occurrence)
      return Exception_Id;
   
   function Exception_Name (X : Exception_Occurrence) return String;
   function Wide_Exception_Name (X : Exception_Occurrence) return Wide_String;
   function Wide_Wide_Exception_Name (X : Exception_Occurrence) return Wide_Wide_String;
   
   function Exception_Information (X : Exception_Occurrence) return String;
   
   procedure Save_Occurrence (Target : out Exception_Occurrence;
                              Source : in Exception_Occurrence);
   
   function Save_Occurrence (Source : Exception_Occurrence)
      return Exception_Occurrence_Access;
   
private
   type Exception_Id is access all String;
   Null_Id : constant Exception_Id := null;
   
   type Exception_Occurrence is record
      Id      : Exception_Id := Null_Id;
      Message : access String := null;
      Traceback : access String := null;
   end record;
   
   Null_Occurrence : constant Exception_Occurrence := 
      (Null_Id, null, null);
end Ada.Exceptions;
"#;
