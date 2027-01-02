//! Our kernel layer runs on every supported TeX Live, and a kernel or expl3 name the newest one has may be absent from
//! an older one: each such name our sources spell states what an older year does with it (OLDTLKERNEL: `tikz_sty.rs`
//! called `\IfDocumentMetadataTF`, absent from TeX Live 2022, and every TikZ document erred there).
use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;

use super::perfect_kernel_batche0::{repo_path, rust_files};

/// The crates whose string literals hold TeX.
const CRATES: &[&str] = &[
  "latexml_core/src",
  "latexml_engine/src",
  "latexml_package/src",
  "latexml_contrib/src",
];

/// The names an older format lacks, each with the years (`tools/old_texlive_names.txt`, by `tools/old_texlive_names.py`).
fn missing_names() -> BTreeMap<String, String> {
  let list = std::fs::read_to_string(repo_path("tools/old_texlive_names.txt")).expect("the list");
  let mut years = "";
  let mut names = BTreeMap::new();
  for line in list.lines().filter(|line| !line.starts_with('#')) {
    if let Some(section) = line.strip_prefix("= ") {
      years = section;
      continue;
    }
    let mut words = line.split(' ');
    let prefix = words.next().filter(|prefix| *prefix != ".").unwrap_or("");
    for word in words {
      names.insert(format!("{prefix}{word}"), years.to_string());
    }
  }
  names
}

/// The control sequences a line of source spells: after a `\` (written `\\` in a plain string), and the text of a
/// `\csname`. A comment line spells none.
fn spelled_names<'a>(name: &'a Regex, line: &'a str) -> impl Iterator<Item = &'a str> {
  let code = if line.trim_start().starts_with("//") {
    ""
  } else {
    line
  };
  name
    .captures_iter(code)
    .map(|found| found.get(1).expect("a name").as_str())
}

const CASE_BLOCK: &str = "defined under a test for `\\__text_codepoint_process:nN`";

/// Such names as `<file> <name>...`, how often the file may spell them, and what an older year does with them. One more
/// spelling fails (a call beside a test of the name); fewer do not: two branches may add and drop one.
const REASONS: &[(&str, usize, &str)] = &[
  // the caller tests that the name exists
  ("aclap_sty.rs @citex@checkblank", 1, "tested"),
  (
    "cleveref_sty.rs IfPackageAtLeastT",
    1,
    "under the kernel's first aid for cleveref of the year (`first_aid`)",
  ),
  (
    "crop_sty.rs stockheight stockwidth",
    6,
    "allocated when absent",
  ),
  (
    "crossreftools_sty.rs @currentHref @currentlabelname",
    8,
    "`\\ifdefined`",
  ),
  (
    "latex.rs __kernel_sys_everyjob:",
    1,
    "tested; an older year has `\\sys_everyjob:`",
  ),
  (
    "latex_constructs_rust_only.rs NewEnvironmentCopy declare@environmentcopy __cmd_provide_env:nnnn",
    6,
    "tested (`\\ifdefined`, `\\cs_if_exist:NT`)",
  ),
  (
    "latex_constructs/mod.rs text_case_switch:nnnn",
    1,
    "tested by its reader",
  ),
  (
    "latex_constructs/mod.rs BCPdata",
    1,
    "tested: without it no language has case rules of its own",
  ),
  (
    "latex_constructs/sect08.rs __text_change_case_codepoint:nnnnn __text_change_case_replace:nnnn",
    3,
    "tested: without it `\\text_uppercase:n` keeps a declared character as it is",
  ),
  (
    "latex_constructs/sect11.rs UseHookWithArguments",
    2,
    "tested: without it the kernel's `\\label` has no hook",
  ),
  (
    "latex_constructs_rust_only.rs __cmd_new_env:nnnn",
    2,
    "tested; an older year gets it as `\\NewDocumentEnvironment`",
  ),
  (
    "tikz_sty.rs IfDocumentMetadataTF",
    1,
    "compared, never called",
  ),
  (
    "siunitx_sty/version3.rs ProcessKeyOptions",
    5,
    "read only over siunitx 3.3 (TeX Live 2024) or later (`missing_in_the_tree`)",
  ),
  (
    "siunitx_sty/version3/compounds.rs exp_args:NnnnV",
    1,
    "read only over siunitx 3.3 (TeX Live 2024) or later (`missing_in_the_tree`)",
  ),
  (
    "siunitx_sty/version3/quantities.rs seq_set_split:NVV",
    1,
    "read only over siunitx 3.3 (TeX Live 2024) or later (`missing_in_the_tree`)",
  ),
  (
    "siunitx_sty/version3/tables.rs keys_set:nx",
    1,
    "read only over siunitx 3.3 (TeX Live 2024) or later (`missing_in_the_tree`)",
  ),
  (
    "siunitx_sty/version3/units.rs prop_item:Ne",
    4,
    "read only over siunitx 3.3 (TeX Live 2024) or later (`missing_in_the_tree`)",
  ),
  ("verbatim_sty.rs @vobeytabs", 2, "tested"),
  (
    "xcolor_sty.rs IfDocumentMetadataTF",
    1,
    "compared, never called",
  ),
  (
    "latex_constructs_rust_only.rs DocumentMetadata IfDocumentMetadataF IfDocumentMetadataT",
    6,
    "defined there",
  ),
  (
    "latex_constructs_rust_only.rs IfDocumentMetadataTF IfFileAtLeastTF tag_resume:n tag_suspend:n",
    5,
    "defined there",
  ),
  (
    "latex_constructs_rust_only.rs __codepoint_to_nfd:n __codepoint_to_nfd:nn codepoint_generate:nn",
    5,
    CASE_BLOCK,
  ),
  (
    "latex_constructs_rust_only.rs __text_change_case_catcode:nn __text_change_case_loop:nnnw",
    2,
    CASE_BLOCK,
  ),
  (
    "latex_constructs_rust_only.rs __text_change_case_lower_sigma:nnnnN __text_codepoint_from_chars:Nw",
    2,
    CASE_BLOCK,
  ),
  (
    "latex_constructs_rust_only.rs __text_codepoint_process:nN",
    2,
    CASE_BLOCK,
  ),
  // compared with a token read
  ("state.rs __cmd_start_optimized:", 1, "compared"),
  (
    "base_utilities/misc.rs __cmd_start_optimized:",
    1,
    "compared",
  ),
  (
    "latex_constructs/sect05.rs __cmd_start_optimized:",
    1,
    "compared",
  ),
  (
    "amsmath_sty.rs __cmd_start_optimized: dollardollar@end",
    2,
    "compared",
  ),
  (
    "etoolbox_sty.rs @make@normalcolbox @outputbox@attachfloats",
    2,
    "a list of names compared",
  ),
  (
    "nameref_sty.rs @secondoffive",
    1,
    "compared: an older hyperref passes `\\@secondoftwo`",
  ),
  // our own definition
  (
    "latex_base.rs IfDocumentMetadataF IfDocumentMetadataT IfDocumentMetadataTF",
    3,
    "defined there",
  ),
  (
    "latex_constructs/sect08.rs DeclareLowercaseMapping DeclareTitlecaseMapping DeclareUppercaseMapping",
    3,
    "defined there",
  ),
  (
    "latex_constructs/sect13.rs AddToNoCaseChangeList MakeTitlecase NoCaseChange in@@",
    17,
    "defined there",
  ),
  (
    "expl3_sty.rs __kernel_codepoint_case:nn",
    1,
    "defined there",
  ),
  (
    "latexml_sty/mod.rs lua_load_module:n sys_if_engine_opentype_p:",
    2,
    "defined there",
  ),
  (
    "latexml_sty/mod.rs sys_if_engine_opentype:F sys_if_engine_opentype:T sys_if_engine_opentype:TF",
    3,
    "defined there",
  ),
  (
    "textcase_sty.rs MakeTitlecase",
    1,
    "our kernel layer defines it (sect13.rs)",
  ),
  ("revtex4_support_sty.rs NoCaseChange", 1, "defined there"),
  // hyperref's and nameref's names, which the 2025 kernel has too
  (
    "backref_sty.rs @currentHref",
    1,
    "hyperref's, which loads backref",
  ),
  ("hyperref_sty.rs @currentHref", 4, "hyperref's own"),
  ("nameref_sty.rs @currentlabelname", 2, "nameref's own"),
  (
    "ar5iv_sty.rs @currentlabelname",
    1,
    "nameref's: `\\NR@gettitle` defines it",
  ),
  (
    "svmult_cls.rs @currentHref",
    1,
    "hyperref's: `\\hyper@anchor` is tested",
  ),
  // expl3 variants and helpers
  (
    "enotez_sty.rs tl_if_eq:xxT",
    1,
    "enotez generates it (enotez.sty:67)",
  ),
  (
    "l3fp_native/mod.rs __fp_function_arg_o:w __fp_sep:",
    2,
    "the native l3fp runs only for the releases in its `PORTED`",
  ),
  (
    "l3fp_native/parse.rs __fp_sep:",
    1,
    "the native l3fp runs only for the releases in its `PORTED`",
  ),
  (
    "zref_clever_sty.rs AddToHookWithArguments tl_set:Ne",
    3,
    "zref-clever 0.4.0 needs the 2023-06-01 kernel; its `e` variant is generated there",
  ),
  // the tagging code of newer kernels
  (
    "array_sty.rs UseTaggingSocket tbl_update_cell_data:",
    6,
    "array before v2.6 has the binding's older `\\insert@column`",
  ),
  (
    "latex_lab_testphase_block_sty.rs NewTemplateType SetKnownTemplateKeys UseInstance",
    4,
    "loaded under `\\DocumentMetadata` (2022-06-01) with the year's templates",
  ),
  (
    "latex_lab_testphase_minipage_sty.rs IfSocketExistsF NewSocket NewTaggingSocket",
    15,
    "loaded under `\\DocumentMetadata` where the kernel has sockets",
  ),
  (
    "longtable_sty.rs UseTaggingSocket",
    1,
    "a stock meaning to compare a copy's with, never run",
  ),
];

/// A name of the newest kernel that an older supported one lacks is spelled only with a reason.
#[test]
fn a_name_an_older_kernel_lacks_has_a_reason() {
  let missing = missing_names();
  assert!(
    missing.contains_key("IfDocumentMetadataTF"),
    "the list reads"
  );
  let spelling = Regex::new(r"(?:\\\\?|csname )([A-Za-z@_:]+)").expect("a regex");
  let mut unexplained = BTreeSet::new();
  let mut spelled = vec![0; REASONS.len()];
  for file in CRATES.iter().flat_map(|dir| rust_files(dir)) {
    let source = std::fs::read_to_string(repo_path(&file)).expect("a source file");
    for name in source
      .lines()
      .flat_map(|line| spelled_names(&spelling, line))
    {
      let Some(years) = missing.get(name) else {
        continue;
      };
      let entry = REASONS.iter().position(|(place, ..)| {
        let mut words = place.split(' ');
        let of_file = words.next().expect("a file");
        file.ends_with(&format!("/{of_file}")) && words.any(|word| word == name)
      });
      if let Some(entry) = entry {
        spelled[entry] += 1;
      }
      if entry.is_none_or(|entry| spelled[entry] > REASONS[entry].1) {
        unexplained.insert(format!("{file}: \\{name} (absent in {years})"));
      }
    }
  }
  assert!(
    unexplained.is_empty(),
    "kernel or expl3 names that a supported older TeX Live lacks. Test that the name exists before the call, use the \
     older spelling, or define it; then say so in REASONS, or raise its count: {unexplained:#?}"
  );
}
