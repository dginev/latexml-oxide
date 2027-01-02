//! The bindings that stand in for an author's file: a journal's, a conference's or a person's class or style that
//! TeX Live has never distributed and LaTeXML does not provide, so a paper that uses it ships its copy (`arxiv.sty`,
//! `neurips_2024.sty`, `JHEP.cls`, `svjour3.cls`, `aa.cls`, …). The binding is a stand-in for that copy, not the file:
//! `\IfFileExists` and `\InputIfFileExists` find the file only when the paper ships it, as TeX does
//! ([`crate::binding::content::binding_counts_as_file`]); witness 2606.27281 (`\IfFileExists{arxiv.sty}` without
//! the file). The copy the paper ships is read after the binding, every definition of a name the binding owns holding
//! only inside the copy's own code, so that its extra commands are defined ("a stand-in's copy provides",
//! [`crate::binding::content`] `read_stand_in_copy`, OXIDIZED_DESIGN_DIVERGENCES #731; 1309.5950's aas_macros.sty
//! `\kms`). Every other compiled binding is the file it is named for — TeX Live's (found where the host's tree
//! lacks it: babel's `italian.ldf` on a trimmed tree), a file TeX Live once distributed ([`FORMER_TEX_LIVE`]: TeX in
//! the paper's era found it, so 1710.04900's harvard.sty `\IfFileExists{html.sty}` loads the html binding), or
//! LaTeXML's own ([`LATEXML_OWN`]; the pools, font maps and drivers such as `pgfsys-latexml.def` need no list).
//!
//! Every registered `.cls`/`.sty`/`.tex` binding TL 2025's kpathsea does not find is on exactly one of the three
//! lists (as is a file a later TeX Live dropped, `aguplus.cls`), by name and case (TeX on a case-sensitive file system
//! finds neither `JHEP.cls` for TL 2007's `jhep.cls` nor `ieeeconf.cls` for `IEEEconf.cls`; TL 2025's `mn2e.cls` is a
//! documentation file of mnras, which kpathsea does not search). TeX Live's history is read from its file lists: the TL 2007 image's
//! `texmf/lists`, the TL 2008 tlpdb, the TL 2009 texmf listing and the tlpdb of every year 2010-2024. Guards:
//! `perfect_kernel_batch68d::author_file_stand_ins_are_bindings_outside_tex_live` (each entry against the registry
//! and kpathsea, the lists disjoint) and `::every_binding_outside_tex_live_is_listed` (the reverse, on a full tree).

use std::cell::Cell;

/// Bindings for files TeX Live distributed once and no longer does, with the years their file lists show them (TL
/// 2007-2024 checked; "before 2007" for the ones the 2026-10-15 ruling names that no list from 2007 on has; aguplus.cls
/// is in TL 2025 and missing from the TL 2026 repository catalog CI's Windows runner read on 2026-12-10). Each answers
/// `\IfFileExists` as a TeX Live file does.
pub const FORMER_TEX_LIVE: &[(&str, &str)] = &[
  ("aastex.cls", "2007-2014"),
  ("aastex.sty", "2007-2014"),
  ("aastex62.cls", "2018"),
  ("aastex63.cls", "2019"),
  ("aastex631.cls", "2020-2024"),
  (
    "aguplus.cls",
    "2025; not in the TL 2026 repository on 2026-12-10",
  ),
  ("cropmark.sty", "2007-2019"),
  ("elsart.cls", "2007-2009"),
  ("elsart1p.cls", "2007-2009"),
  ("elsart3p.cls", "2007-2009"),
  ("elsart5p.cls", "2007-2009"),
  ("html.sty", "before 2007"),
  ("luximono.sty", "before 2007"),
  ("phyzzx.plus", "2007-2009"),
  ("phyzzx.tex", "2007-2009"),
  ("psfig.sty", "2007"),
  ("psfig.tex", "before 2007"),
  ("rsfs.sty", "before 2007"),
  ("scrpage.sty", "2007-2012"),
  ("scrpage2.sty", "2007-2019"),
  ("slashbox.sty", "2007-2009"),
  ("undertilde.sty", "2007-2009"),
];

/// LaTeX's standard classes whose names any class may define again ([`crate::binding::own_file`]); report's are among
/// them.
pub const STANDARD_CLASSES: &[&str] = &["article.cls", "book.cls"];

/// LaTeXML's own `.cls`/`.sty`/`.tex` bindings that TeX Live does not distribute: they are the files they are named
/// for — LaTeXML's styles (`latexml.sty`, `lxRDFa.sty`, `ar5iv.sty`, `latexmlman.sty`, `xylatexml.tex`), its fallback
/// class `OmniBus.cls`, the shared cores the class bindings load (`ams_core.cls`, the `_support` styles) and the test
/// fixtures (`keysetopt.sty`, `lxtesttemplate.sty`).
pub const LATEXML_OWN: &[&str] = &[
  "OmniBus.cls",
  "aa_support.sty",
  "aas_support.sty",
  "ams_core.cls",
  "ams_support.sty",
  "ar5iv.sty",
  "babel_support.sty",
  "elsart_support.sty",
  "elsart_support_core.sty",
  "icml_support.sty",
  "ims_support.sty",
  "inst_support.sty",
  "iopart_support.sty",
  "latexml.sty",
  "latexmlman.sty",
  "lxRDFa.sty",
  "mn2e_support.sty",
  "pstricks_support.sty",
  "revtex3_support.sty",
  "revtex4_support.sty",
  "sv_support.sty",
  "xylatexml.tex",
  "keysetopt.sty",
  "lxtesttemplate.sty",
];

/// The stand-ins ([module docs](self)), by the binding's file name.
pub const AUTHOR_FILE_STAND_INS: &[&str] = &[
  "AGILEpsr.sty",
  "BSAXPwork.sty",
  "BSAXwork.sty",
  "BZpap.sty",
  "BoxedEPS.tex",
  "BoxedEPSF.tex",
  "CECS.cls",
  "Definitions/mdpi.cls",
  "IEEEAerospaceCLS.cls",
  "IEEEapm.cls",
  "IEEEoj.cls",
  "IEEEojcsys.cls",
  "IEEEtaes.cls",
  "IEEEtai.cls",
  "INTERSPEECH2021.sty",
  "INTERSPEECH2022.sty",
  "INTERSPEECH2023.sty",
  "Interspeech.cls",
  "JHEP.cls",
  "JHEP2.cls",
  "JHEP3.cls",
  "JINST.cls",
  "MRM.cls",
  "NJDnatbib.sty",
  "PRIMEarxiv.sty",
  "PoS.cls",
  "SCIS2024.cls",
  "SNmult.cls",
  "WileyASNA-v1.cls",
  "WileyMSP-template.cls",
  "WileyNJD-v1.cls",
  "WileyNJD-v2.cls",
  "WileyNJDv5.cls",
  "aa.cls",
  "aaai.sty",
  "aamas.cls",
  "aas2pp4.sty",
  "aas_macros.sty",
  "aasms.sty",
  "aaspp.sty",
  "aaspptwo.sty",
  "aastex7.cls",
  "aastex70.cls",
  "acl.sty",
  "aclap.sty",
  "aero.cls",
  "agile7th.sty",
  "agujournal2019.cls",
  "agutexSI2019.cls",
  "aipcheck.tex",
  "aipproc.cls",
  "aipproc.sty",
  "aistats.sty",
  "aistats2026.sty",
  "aistats2e.sty",
  "aistats2eM.sty",
  "aj_pt4.sty",
  "alggeom.cls",
  "amsppt.cls",
  "an.cls",
  "apjfonts.sty",
  "apjpt4.sty",
  "appolb.cls",
  "arxbj.cls",
  "arximspdf.cls",
  "arxiv.sty",
  "arxstspdf.cls",
  "asme2ej.cls",
  "atlasdoc.cls",
  "autart.cls",
  "axodraw.sty",
  "bmcart.cls",
  "bmvc2k.cls",
  "bmvc2k_natbib.sty",
  "boxedeps.sty",
  "boxedeps.tex",
  "bullsrsl.cls",
  "bytedance_seed.cls",
  "ceurart.cls",
  "cimart.cls",
  "cimento.cls",
  "citesort.sty",
  "clear2025.cls",
  "cmcal.sty",
  "colacl.sty",
  "colap.sty",
  "coling.sty",
  "colm.sty",
  "colm2025_conference.sty",
  "colt2024.cls",
  "colt2025.cls",
  "colt2026.cls",
  "compositio.cls",
  "conll.sty",
  "copernicus.cls",
  "corl.sty",
  "crckapb.sty",
  "cvpr.sty",
  "cvpr2023.sty",
  "cvpr2024.sty",
  "cvpr2025.sty",
  "czipreprint.cls",
  "czjphys.cls",
  "daj.cls",
  "deluxe.sty",
  "deluxetable.sty",
  "dgruyter.sty",
  "diagrams.sty",
  "diagrams.tex",
  "dmtcs-episciences.cls",
  "doublespace.sty",
  "eacl.sty",
  "eaclap.sty",
  "ecai.cls",
  "ecrc.sty",
  "edpsmath.cls",
  "egpubl.cls",
  "elife.cls",
  "els-mrw.cls",
  "elsart.sty",
  "emlines.sty",
  "emnlp-ijcnlp.sty",
  "emnlp.sty",
  "emulateapj.sty",
  "emulateapj5.sty",
  "entcs.cls",
  "entics.cls",
  "epl.cls",
  "epl2.cls",
  "epsbox.sty",
  "eptcs.cls",
  "equation.sty",
  "equations.sty",
  "espcrc.sty",
  "fairmeta.cls",
  "fcs.cls",
  "floatfig.sty",
  "fullname.sty",
  "gen-j-l.cls",
  "gen-m-l.cls",
  "gen-p-l.cls",
  "geophysics.cls",
  "gretsi.cls",
  "gtpart.cls",
  "hha.cls",
  "hld.cls",
  "iccv.sty",
  "iccvw.sty",
  "iclr.sty",
  "icml.sty",
  "icml2016.sty",
  "icml2017.sty",
  "icml2018.sty",
  "icml2019.sty",
  "icml2020.sty",
  "icml2021.sty",
  "icml2022.sty",
  "icml2023.sty",
  "icml2024.sty",
  "icml2025.sty",
  "ieeeaccess.cls",
  "ieeecolor.cls",
  "ieeeconf.cls",
  "ieeetj.cls",
  "ifacconf.cls",
  "ijcai.sty",
  "imsart.cls",
  "imsart.sty",
  "informs.cls",
  "interact.cls",
  "iopams.sty",
  "iopart.cls",
  "ioplppt.cls",
  "iucr.cls",
  "jabbrv.sty",
  "jair.sty",
  "jcappub.sty",
  "jcm.cls",
  "jfm.cls",
  "jgcc.cls",
  "jheppub.sty",
  "jhrs.cls",
  "jinstpub.sty",
  "jmlr2e.sty",
  "jmlr2e_preprint.sty",
  "jpc.sty",
  "jpconf.cls",
  "just.cls",
  "kao.sty",
  "kapproc.cls",
  "kbordermatrix.sty",
  "l-aa-ps.cls",
  "l-aa.cls",
  "l4dc2026.cls",
  "laa.cls",
  "lanlmac.tex",
  "lipics-v2019.cls",
  "lipics-v2021.cls",
  "lipics-v2024.cls",
  "lipics.cls",
  "lmcs.cls",
  "mdpi.cls",
  "memsait.sty",
  "midl.cls",
  "mn.cls",
  "mn2e.cls",
  "moduli.cls",
  "mprocl.sty",
  "mssymb.tex",
  "naacl.sty",
  "naaclhlt.sty",
  "nature-pre.cls",
  "nature_mod.cls",
  "neurips.sty",
  "neurips_2019.sty",
  "neurips_2020.sty",
  "neurips_2021.sty",
  "neurips_2022.sty",
  "neurips_2023.sty",
  "neurips_2024.sty",
  "neurips_2025.sty",
  "neurips_2026.sty",
  "neus2025.cls",
  "nic-series.cls",
  "nips.sty",
  "oasics-v2019.cls",
  "oasics-v2021.cls",
  "ol2.sty",
  "openmoss.cls",
  "opex3.sty",
  "optica-article.cls",
  "osajnl.sty",
  "osajnl2.sty",
  "pasa.cls",
  "pasj00.cls",
  "pasj01.cls",
  "pasj02.cls",
  "paspconf.sty",
  "picins.sty",
  "pnas-new.cls",
  "pos.sty",
  "proofwiki.sty",
  "ptephy.cls",
  "ptephy_v1.cls",
  "ptephy_v2.cls",
  "ragslab.sty",
  "rasti.cls",
  "revtex.cls",
  "revtex.sty",
  "revtex4.sty",
  "rmaa.cls",
  "sagej.cls",
  "scicite.sty",
  "selfevolagent.cls",
  "setstack.sty",
  "siamart.cls",
  "siamltex.cls",
  "siamonline.cls",
  "siamproceedings.sty",
  "sigma.cls",
  "smc_ieeeconf.cls",
  "sn-jnl.cls",
  "solarphysics.cls",
  "spconf.sty",
  "sprocl.sty",
  "stwol.sty",
  "svjour.cls",
  "svjour1.cls",
  "svjour2.cls",
  "svjour3.cls",
  "svmono.cls",
  "svmult.cls",
  "svproc.cls",
  "tac.cls",
  "tacl.sty",
  "tcilatex.tex",
  "theapa.sty",
  "tlp.cls",
  "tmlr.sty",
  "turing.sty",
  "uai2025.cls",
  "usenix.sty",
  "vgtc.cls",
  "vmsta.cls",
  "wacv.sty",
  "webofc.cls",
  "widetext.sty",
  "wileyNJDv5.cls",
  "wlpeerj.cls",
  "ws-ijgmmp.cls",
  "ws-ijmpa.cls",
  "ws-ijmpb.cls",
  "ws-ijmpc.cls",
  "ws-ijmpd.cls",
  "ws-ijmpe.cls",
  "ws-mpla.cls",
  "ws-mplb.cls",
  "ws-p8-50x6-00.cls",
  "ws-procs961x669.cls",
  "ws-procs9x6.cls",
  "ws-rv-har.sty",
  "ws-rv9x6.cls",
];

/// TeX Live files whose copy the paper ships under the file's own name is read after their binding, keeping what the
/// binding declares (OD #731 rule 15). Not stand-ins: with no shipped copy the load is the binding's alone. AASTeX 5's
/// for its page (1403.0870), not a 6+ class under that name (`content::leave_papers_copy_unread`).
pub const PAPER_COPIES_READ: &[&str] = &["aastex.cls", "longtable.sty"];

/// Author files whose binding answers only where TeX finds no file of the name: Springer's svjour journal option
/// files, which a paper's svjour.cls copy reads by `\InputIfFileExists{sv\CurrentOption.clo}` and which neither TeX
/// Live nor most of those papers ship (hep-lat0604004, hep-lat0606006, nucl-ex0607018). A file that exists is read as
/// TeX reads it, as part of the copy (`content::input_definitions`); the binding makes the class's journal check pass.
pub const BOUND_WHERE_ABSENT: &[&str] = &["svcmp.clo", "svepj.clo", "svglobal.clo"];

// (case-insensitive, as `find_file`'s binding lookup is (Perl pathname_find): a mis-cased `SVepj.clo` finds the binding
// where TeX on a case-sensitive file system finds no file; no witness)
fn is_bound_where_absent(file: &str) -> bool {
  BOUND_WHERE_ABSENT
    .iter()
    .any(|name| name.eq_ignore_ascii_case(file))
}

/// Is `file` on [`BOUND_WHERE_ABSENT`] and found as a file (the paper's own, or a tree's): read raw, not its binding?
pub fn file_replaces_binding(file: &str) -> bool {
  is_bound_where_absent(file) && crate::binding::content::find_file(file, None).is_some()
}

/// Is `file` on [`BOUND_WHERE_ABSENT`] and its binding not to be loaded: a file of the name is found, or no class option
/// asks for it ([`bound_only_for_a_copy`])?
pub fn binding_stands_aside(file: &str) -> bool {
  bound_only_for_a_copy(file) || file_replaces_binding(file)
}

/// Is `file` on [`BOUND_WHERE_ABSENT`] outside a class's `\DeclareOption*` code ([`ClassDefaultOptionGuard`])? Then its
/// binding is no file, to `\IfFileExists` or `\input`: TeX finds none, and only the class option asking for it is
/// answered (svjour.cls:87-91, under any name: 1201.6028's journal.cls; pdflatex "Not found." in a document).
pub fn bound_only_for_a_copy(file: &str) -> bool {
  is_bound_where_absent(file) && !CLASS_DEFAULT_OPTION.with(|c| c.get())
}

thread_local! {
  static CLASS_DEFAULT_OPTION: Cell<bool> = const { Cell::new(false) };
}

/// RAII guard: while it lives, a class's `\DeclareOption*` code runs for an undeclared option
/// (`content::execute_default_option_internal`, `\default@ds`); the previous state is restored on drop.
pub struct ClassDefaultOptionGuard(bool);

impl ClassDefaultOptionGuard {
  pub fn new() -> Self { ClassDefaultOptionGuard(CLASS_DEFAULT_OPTION.with(|c| c.replace(true))) }
}

impl Default for ClassDefaultOptionGuard {
  fn default() -> Self { Self::new() }
}

impl Drop for ClassDefaultOptionGuard {
  fn drop(&mut self) { CLASS_DEFAULT_OPTION.with(|c| c.set(self.0)); }
}

/// Is `file` on [`PAPER_COPIES_READ`], with no user binding ahead of the compiled one?
pub fn is_a_paper_copy_read(file: &str) -> bool {
  PAPER_COPIES_READ
    .iter()
    .any(|name| name.eq_ignore_ascii_case(file))
    && crate::state::local_binding_file(file).is_none()
}

/// Is the paper's copy of `file` read after its binding: a stand-in's ([`stands_in_for_an_author_file`]), or the copy
/// the paper ships of a TeX Live file on [`PAPER_COPIES_READ`] (`papers_own_copy`, found in the paper's source only)?
pub fn reads_the_papers_copy(file: &str) -> bool {
  // (a request with a folder too, whose binding answers by the bare name: 2405.18387's `assets/equations`)
  stands_in_for_an_author_file(file.rsplit(['/', '\\']).next().unwrap_or(file))
    || (is_a_paper_copy_read(file) && crate::binding::content::ships_requested_copy(file))
}

/// Is `file` (`arxiv.sty`) the name of a binding that stands in for an author's file? Matched without regard to
/// case, as the binding registry matches a request (`jhep.cls` → `JHEP.cls`). It stands in on every tree: a paper's copy
/// is read after it (TeX reads the document's directory first), and where the paper ships none, a later tree's own file
/// (TL 2026's `rasti.cls`) answers `\IfFileExists` by the disk search made before the binding is asked.
/// A stand-in is the compiled binding: a user's binding found ahead of it in the search paths (`lipics-v2021.cls.rhai`
/// beside the document or under `--path`) is the file itself, as Perl's first `.ltxml` found is (Package.pm:2127-2129),
/// and no copy is read after it (#947).
pub fn stands_in_for_an_author_file(file: &str) -> bool {
  AUTHOR_FILE_STAND_INS
    .iter()
    .any(|name| name.eq_ignore_ascii_case(file))
    && crate::state::local_binding_file(file).is_none()
}
