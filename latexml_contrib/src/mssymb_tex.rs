use latexml_package::{prelude::*, shipped_class::leave_copy_unread};

LoadDefinitions!({
  // (nor is the paper's file read where it is ten lines that input plain TeX's amssym.def and amssym.tex: math9408215)
  leave_copy_unread(
    "mssymb.tex",
    "amsfonts and amssymb have its letters and symbols",
  );
  RequirePackage!("amsfonts");
  RequirePackage!("amssymb");
  Let!("\\goth", "\\frak");
});
