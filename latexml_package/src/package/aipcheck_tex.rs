use crate::{prelude::*, shipped_class::leave_copy_unread};

// Perl: aipcheck.tex.ltxml — comment says "Do nothing". Pure stub.
// Paper 0809.2681 does `\input{aipcheck}` which hits this dispatch.
LoadDefinitions!({
  // (it stops the run, `\stop`, where the author's TeX lacks a file or `\fmtversion` has no slashes: 1101.0669)
  leave_copy_unread(
    "aipcheck.tex",
    "it only checks the author's TeX installation",
  );
});
