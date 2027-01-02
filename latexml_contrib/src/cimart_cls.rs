//! Stub for `cimart` class (CiM = Communications in Mathematics).
use latexml_package::prelude::*;

LoadDefinitions!({
  LoadClass!("OmniBus");
  RequirePackage!("amsmath");
  RequirePackage!("amsthm");
  // Eager xcolor preload removed for Perl parity: it makes a later document
  // xcolor[table] load a no-op, so colortbl/array never load and array m{}/b{}
  // columns break (Unrecognized tabular template -> Extra alignment tab). The
  // document loads xcolor itself; color/definecolor stay via hyperref->color.
  // See ifacconf_cls.rs and SYNC_STATUS (eager-xcolor cluster).
  RequirePackage!("hyperref");

  // CiM frontmatter — preserve author content.
  DefMacro!("\\YEAR{}", "\\@add@frontmatter{ltx:note}[role=year]{#1}");
  DefMacro!(
    "\\VOLUME{}",
    "\\@add@frontmatter{ltx:note}[role=volume]{#1}"
  );
  DefMacro!("\\ISSUE{}", "\\@add@frontmatter{ltx:note}[role=issue]{#1}");
  DefMacro!(
    "\\NUMBER{}",
    "\\@add@frontmatter{ltx:note}[role=number]{#1}"
  );
  DefMacro!("\\DOI{}", "\\@add@frontmatter{ltx:note}[role=doi]{#1}");
  DefMacro!(
    "\\msc{}",
    "\\@add@frontmatter{ltx:classification}[scheme=MSC,name={MSC 2020:~}]{#1}"
  );
  // (`\authors[short]{full}`, as the class's own fields: cimart.cls:146-163)
  Let!("\\lx@cim@authors", "\\authors");
  DefMacro!("\\authors[]{}", "\\lx@cim@authors{#2}");
  // cimart.cls:205-246: `\authorinfo[name]{address}{email}`, an empty address not printed. Each goes to the author the name
  // spells (`fuzzy:`), else, as with no name, to the only author or the block (2603.20302, 2312.16536, 2605.23799).
  DefMacro!(
    "\\authorinfo[]{}{}",
    "\\if\\relax\\detokenize{#2}\\relax\\else\\lx@add@affiliation[label={fuzzy:#1}]{#2}\\fi\\if\\relax\\detokenize{#3}\\relax\\else\\lx@add@email[label={fuzzy:#1}]{#3}\\fi"
  );
  // (cimart.cls:284-287; a document's own stands first and counts)
  RawTeX!(r"\AtEndDocument{\bibliographystyle{abbrv}}");
  DefMacro!(
    "\\EditInfo{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=edit-info]{#1 #2 #3}"
  );
});
