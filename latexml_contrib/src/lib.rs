//! Bindings beyond Perl LaTeXML's tree, and the runtime (Rhai) bindings of latexml-oxide.
//!
//! The compiled bindings here cover packages and classes Perl LaTeXML does not ship (largely the ar5iv bindings:
//! journal and conference classes and styles). [`BINDINGS`] lists them and [`dispatch`] loads one by file name; a
//! conversion asks it before `latexml_package`. With the `runtime-bindings` feature (a default), `script_bindings`
//! runs a binding written in [Rhai](https://rhai.rs) (`<pkg>.sty.rhai`, `<class>.cls.rhai`) found beside a document
//! or on the search path, without a recompile; a `.rhai` beside the document wins over every compiled binding. It is
//! the only module that embeds Rhai.
//!
//! Read next: the [Rhai guide](https://github.com/dginev/latexml-oxide/blob/main/docs/parity/RHAI_BINDINGS_GUIDE.md), the
//! [cheat sheet](https://github.com/dginev/latexml-oxide/blob/main/latexml_contrib/src/script_bindings/CHEATSHEET.md), and
//! [SUPPORTED_PACKAGES.md](https://github.com/dginev/latexml-oxide/blob/main/docs/SUPPORTED_PACKAGES.md).

// `latexml_engine` carries the macro layer (`DefMacro!`, `LoadDefinitions!`,
// `compile_*!`) since the engine extraction; latexml_package keeps the
// prelude that adds `package::*` etc. (no #[macro_use] needed on
// latexml_package — it forwards macros transparently via the
// `pub extern crate latexml_engine` re-export, but contrib gets them
// directly here.)
#[macro_use]
extern crate latexml_engine;
extern crate latexml_package;
#[macro_use]
extern crate latexml_codegen;
use latexml_core::{
  binding::{load_once::load_once, own_file::BindingDefinitions},
  common::error::*,
  state::{
    binding_entry_matches as matches_entry, binding_entry_matches_nocase as matches_entry_nocase,
  },
};

// Runtime script bindings (docs/parity/script_bindings_plan.md). Feature-gated; OFF by
// default. The ONLY module that embeds Rhai.
#[cfg(feature = "runtime-bindings")]
pub mod script_bindings;

/// Forgets what one conversion leaves on its thread for the next (a persistent worker converts many on one thread),
/// beside `latexml_engine`'s and `latexml_package`'s `reset_conversion_state`: the names of the Rhai closures
/// installed as macros (`\CODE(n)`) count from one again in each conversion.
pub fn reset_conversion_state() {
  minted_frozencache::reset_cache();
  #[cfg(feature = "runtime-bindings")]
  script_bindings::reset_conversion_state();
}

// =======================
// Adding custom bindings:
// =======================
//
// I. Add your custom binding definition as a module delcaration here
// apackage_sty / filelistclass_cls / myclass_cls: test-local structure fixtures,
// now local `.rhai` next to tests/structure_rhai (Perl t/structure/*.ltxml).
pub mod and_by_meaning;
pub mod discard_env;
pub mod keysetopt_sty;
pub mod keytheorems_sty;
pub mod meta_class;
pub mod shipped_class;
// mykeyval_sty / myxkeyval_sty: test-local keyval fixtures, now local `.rhai`
// next to tests/keyval_rhai (Perl t/keyval/{mykeyval,myxkeyval}.sty.ltxml).
pub mod mytemplate_sty;
// xkvdop1-6: test-local fixtures, now local `.rhai` next to the keyval_options
// tests (Perl t/keyval_options/xkvdop*.{sty,cls}.ltxml).
// xkvview_sty: consolidated into latexml_package (Perl Package/xkvview.sty.ltxml)

// ar5iv-bindings ports
pub mod aaai_sty;
pub mod aamas_cls;
pub mod abntex2cite_sty;
pub mod achemso_cls;
pub mod acl_sty;
pub mod aclap_sty;
pub mod aero_cls;
pub mod agujournal2019_cls;
pub mod aguplus_cls;
pub mod aistats_sty;
pub mod alegreyasans_sty;
pub mod algpseudocodex_sty;
pub mod aliascnt_sty;
pub mod aligned_overset_sty;
pub mod amsdtx_cls;
pub mod amsldoc_cls;
pub mod an_cls;
pub mod animate_sty;
pub mod aomart_cls;
pub mod apa6_cls;
pub mod apa7_cls;
pub mod apa_cls;
pub mod apacite_sty;
pub mod appolb_cls;
pub mod apxproof_sty;
pub mod ar5iv_sty;
pub mod arabtex_sty;
pub mod arxbj_cls;
pub mod arxiv_sty;
pub mod arydshln_sty;
pub mod ascmac_sty;
pub mod asme2ej_cls;
pub mod autart_cls;
pub mod autobreak_sty;
pub mod autofe_sty;
pub mod axessibility_sty;
pub mod backref_sty;
pub mod beilstein_cls;
pub mod bibentry_sty;
pub mod biblatex_control;
pub mod biblatex_sty;
pub mod bicaption_sty;
pub mod bmcart_cls;
pub mod bmvc2k_cls;
pub mod breqn_sty;
pub mod bussproofs_sty;
pub mod bxjsarticle_cls;
pub mod bxjsbook_cls;
pub mod bxjsreport_cls;
pub mod bxjsslide_cls;
pub mod bytedance_seed_cls;
pub mod capt_of_sty;
pub mod caption2_sty;
pub mod cas_dc_cls;
pub mod catchfile_sty;
pub mod ccaption_sty;
pub mod cclayout_sty;
pub mod centernot_sty;
pub mod ceurart_cls;
pub mod changepage_sty;
pub mod changes_sty;
pub mod chemformula_sty;
pub mod chemnum_sty;
pub mod chngpage_sty;
pub mod cimart_cls;
pub mod cimento_cls;
pub mod circledsteps_sty;
pub mod cjk_sty;
pub mod cjkutf8_sty;
pub mod cjs_rcs_article_cls;
pub mod clefval_sty;
pub mod cmcal_sty;
pub mod collcell_sty;
pub mod colm2025_conference_sty;
pub mod colortab_sty;
pub mod colortab_tex;
pub mod colt2024_cls;
pub mod combine_cls;
pub mod commath_sty;
pub mod copernicus_cls;
pub mod cprotect_sty;
pub mod crckapb_sty;
pub mod crossreftools_sty;
pub mod curve2e_sty;
pub mod cuted_sty;
pub mod cvpr_sty;
pub mod czjphys_cls;
pub mod daj_cls;
pub mod datetime2_sty;
pub mod datetime_sty;
pub mod dblfloatfix_sty;
pub mod deluxe_sty;
pub mod derivative_sty;
pub mod dgruyter_sty;
pub mod dhucs_sty;
pub mod diagrams_sty;
pub mod diagrams_tex;
pub mod directory_sty;
pub mod dmtcs_episciences_cls;
pub mod doclicense_sty;
pub mod ecai_cls;
pub mod ecrc_sty;
pub mod gtpart_cls;
pub mod hld_cls;
pub mod iclr_sty;
pub mod imakeidx_sty;
pub mod jurabib_sty;
pub mod kao_sty;
pub mod kapproc_cls;
pub mod kbordermatrix_sty;
pub mod kluwer_cls;
pub mod knittingpattern_cls;
pub mod lni_cls;
pub mod midl_cls;
pub mod showidx_sty;
pub mod siamproceedings_sty;
pub mod splitidx_sty;
pub mod usenix_sty;
// ed_sty: consolidated into latexml_package (Perl Package/ed.sty.ltxml)
pub mod bfhlayout_sty;
pub mod brief_cls;
pub mod bullsrsl_cls;
pub mod edpsmath_cls;
pub mod egpubl_cls;
pub mod ejpecp_cls;
pub mod elife_cls;
pub mod els_mrw_cls;
pub mod emlines_sty;
pub mod entics_cls;
pub mod envmath_sty;
pub mod epsbox_sty;
pub mod equations_sty;
pub mod eso_pic_sty;
pub mod examdesign_cls;
pub mod fairmeta_cls;
pub mod fancyvrb_ex_sty;
pub mod fcs_cls;
pub mod figbib_sty;
pub mod figcaps_sty;
pub mod fontawesome5_sty;
pub mod fontawesome_sty;
pub mod footnpag_sty;
pub mod forest_sty;
pub mod fp_sty;
pub mod fullname_sty;
pub mod g_brief2_cls;
pub mod g_brief_cls;
pub mod geophysics_cls;
pub mod getfiledate_sty;
pub mod glyphtounicode_tex;
pub mod gretsi_cls;
pub mod harvmac_tex;
pub mod hepnames_sty;
pub mod hepparticles_sty;
pub mod hpstatement_sty;
pub mod hypdestopt_sty;
pub mod hyphenat_sty;
pub mod iccv_sty;
pub mod ieeeaccess_cls;
pub mod ieeeaerospace_cls;
pub mod ieeecolor_cls;
pub mod ieeeoj_cls;
pub mod ieeeojcsys_cls;
pub mod ieeetaes_cls;
pub mod ifacconf_cls;
// ifdraft_sty: consolidated into latexml_package (Perl Package/ifdraft.sty.ltxml)
pub mod alggeom_cls;
pub mod assoccnt_sty;
pub mod atlasdoc_cls;
pub mod autonum_sty;
pub mod bidi_sty;
pub mod bmvc2k_natbib_sty;
pub mod cecs_cls;
pub mod clear2025_cls;
pub mod compositio_cls;
pub mod czipreprint_cls;
pub mod epl_cls;
pub mod eptcs_cls;
pub mod gauss_sty;
pub mod hha_cls;
pub mod hvfloat_sty;
pub mod ieeetj_cls;
pub mod ifoddpage_sty;
pub mod ijsra_cls;
pub mod imsart_cls;
pub mod imsart_sty;
pub mod informs_cls;
pub mod interact_cls;
pub mod interspeech_cls;
pub mod interspeech_sty;
pub mod iucr_cls;
pub mod jabbrv_sty;
pub mod jair_sty;
pub mod jcappub_sty;
pub mod jcm_cls;
pub mod jfm_cls;
pub mod jgcc_cls;
pub mod jhrs_cls;
pub mod jinst_cls;
pub mod jinstpub_sty;
pub mod jmlr2e_sty;
pub mod jmlr_cls;
pub mod jpc_sty;
pub mod jpconf_cls;
pub mod koma_script;
pub mod kotexutf_sty;
pub mod l3draw_sty;
pub mod l_aa_cls;
pub mod lanlmac_tex;
pub mod latexmlman_sty;
pub mod latexrelease_sty;
pub mod letltxmacro_sty;
pub mod lettrine_sty;
pub mod libertine_sty;
pub mod lipics_cls;
pub mod lmcs_cls;
pub mod ltablex_sty;
pub mod ltluatex_tex;
pub mod ltnews_cls;
pub mod ltxdockit_cls;
pub mod luacode_sty;
pub mod luatexbase_sty;
pub mod marginfix_sty;
pub mod mathpartir_sty;
pub mod mathspec_sty;
pub mod mciteplus_sty;
pub mod mdframed_sty;
pub mod mdpi_cls;
pub mod memoir_cls;
pub mod memsait_sty;
pub mod mhchem_sty;
pub mod minted_frozencache;
pub mod minted_sty;
pub mod mnsymbol_sty;
pub mod modernposter_cls;
pub mod moduli_cls;
pub mod morefloats_sty;
pub mod mrm_cls;
pub mod mssymb_tex;
pub mod multibbl_sty;
pub mod multibib_sty;
pub mod nag_sty;
pub mod nature_pre_cls;
pub mod nccmath_sty;
pub mod needspace_sty;
pub mod newpxmath_sty;
pub mod nicematrix_sty;
pub mod nicseries_cls;
pub mod njdnatbib_sty;
pub mod nlctuserguide_sty;
pub mod nmbib_sty;
pub mod nomentbl_sty;
pub mod oldgerm_sty;
pub mod oldlfont_sty;
pub mod openmoss_cls;
pub mod optica_article_cls;
pub mod osa_journal_sty;
pub mod oup_authoring_template_cls;
pub mod pasa_cls;
pub mod pasj00_cls;
pub mod pasj01_cls;
pub mod pasj02_cls;
pub mod pax_sty;
pub mod pb_diagram_sty;
pub mod pdfcomment_sty;
pub mod perpage_sty;
pub mod phy_ab_braket_sty;
pub mod phyzzx_plus;
pub mod phyzzx_tex;
pub mod pinlabel_sty;
pub mod piton_sty;
pub mod primearxiv_sty;
pub mod program_sty;
pub mod projlib_author_sty;
pub mod pst_all_sty;
pub mod pst_pdf_sty;
pub mod pst_plot_sty;
pub mod pst_plot_tex;
pub mod ptephy_cls;
pub mod quotchap_sty;
pub mod ragslab_sty;
pub mod rasti_cls;
pub mod rccol_sty;
pub mod refstyle_sty;
pub mod resphilosophica_cls;
pub mod rmaa_cls;
pub mod robustindex_sty;
pub mod rotfloat_sty;
pub mod rsphrase_sty;
pub mod sagej_cls;
pub mod savetrees_sty;
pub mod schooldocs_sty;
pub mod scicite_sty;
pub mod scrartcl_cls;
pub mod scrbase_sty;
pub mod scrbook_cls;
pub mod scrkbase_sty;
pub mod scrlfile_sty;
pub mod scrlogo_sty;
pub mod scrpage2_sty;
pub mod scrpage_sty;
pub mod scrreprt_cls;
pub mod solarphysics_cls;
pub mod sourcecodepro_sty;
pub mod spconf_sty;
pub mod spotcolor_sty;
pub mod tabls_sty;
pub mod tac_cls;
pub mod tagpdf_sty;
pub mod tex_label_sty;
pub mod textpos_sty;
pub mod tgpagella_sty;
pub mod theapa_sty;
pub mod theoremref_sty;
pub mod titleps_sty;
pub mod titleref_sty;
pub mod tocbasic_sty;
pub mod tocloft_sty;
pub mod typearea_sty;
pub mod uiucthesis_cls;
pub mod underscore_ltx_sty;
pub mod unicode_math_sty;
pub mod versonotes_sty;
pub mod vgtc_cls;
pub mod ws_procl_sty;
pub mod ws_rv_har_sty;
pub mod xecjk_sty;
// scipost_cls: removed — SciPost.cls (and SciPostMod variants) raw-load like
// Perl (no binding). See the registration site below. Task #273.
mod jmlr_authors;
pub mod ltxtable_sty;
pub mod paspconf_sty;
pub mod pnas_new_cls;
pub mod scis2024_cls;
pub mod scrlayer_scrpage_sty;
pub mod scrlayer_sty;
pub mod selfevolagent_cls;
pub mod semantic_sty;
pub mod setstack_sty;
mod siam_numbering;
pub mod siamart_cls;
pub mod siamltex_cls;
pub mod sigma_cls;
pub mod silence_sty;
pub mod smc_ieeeconf_cls;
pub mod smfart_cls;
pub mod sn_jnl_cls;
pub mod spie_cls;
pub mod srdp_tables_sty;
pub mod stix2_sty;
pub mod stix_sty;
pub mod svg_extract_sty;
pub mod svn_multi_sty;
pub mod svninfo_sty;
pub mod svproc_cls;
pub mod tabu_sty;
pub mod tabularht_sty;
pub mod tabularray_sty;
pub mod tipa_sty;
pub mod tkz_euclide_sty;
pub mod tlp_cls;
pub mod uai2025_cls;
pub mod ucs_sty;
pub mod updatemarks_sty;
pub mod uspatent_cls;
pub mod ut_thesis_cls;
pub mod vmsta_cls;
mod vtex_authors;
pub mod webofc_cls;
pub mod widetext_sty;
pub mod wileyasna_cls;
pub mod wileymsp_template_cls;
pub mod wileynjd_cls;
pub mod wlpeerj_cls;
pub mod wrapft_sty;
pub mod ws_journal_cls;
pub mod ws_p8_50x6_00_cls;
pub mod ws_procs_cls;
pub mod xkeymask_sty;
pub mod xltabular_sty;
pub mod xr_sty;
pub mod xwatermark_sty;
pub mod zref_clever_sty;
pub mod zref_perpage_sty;

/// Type of a binding loader fn — matches the return type of every
/// `*::load_definitions` in this crate.
pub type BindingLoader = fn() -> Result<()>;

/// Single source of truth for contrib bindings. Pairs a filename (`name`,
/// `ext`) with its `load_definitions` fn. Used by `dispatch` (runtime
/// loader) and by `class_binding_names` (consumed by
/// `latexml_core::binding::content::load_class` for the prefix-match
/// fallback alongside `latexml_package::BINDINGS`).
///
/// II. Connect the filename to the `load_definitions` function of your
///     `.rs` binding by adding a new row here.
pub const BINDINGS: &[(&str, &str, BindingLoader)] = &[
  // `apackage`/`filelistclass`/`lxtestclass` (the Perl `myclass.cls` fixture,
  // renamed so it never intercepts a real paper's bundled `myclass.cls`) were
  // test-local fixtures; they now live as local `.rhai` next to
  // tests/structure_rhai (gated to `runtime-bindings`).
  ("keysetopt", "sty", keysetopt_sty::load_definitions),
  ("keytheorems", "sty", keytheorems_sty::load_definitions),
  // Test-only fixture (defines `\hw`), registered under a deliberately
  // unique name `lxtesttemplate` (not `mytemplate`) so it does NOT intercept
  // real arXiv papers that bundle their OWN `mytemplate.sty`. Such papers
  // raw-load their .sty under INCLUDE_STYLES (defining the paper's macros);
  // a global `mytemplate` binding shadowed that → 100-error FATAL (witness
  // 1810.07512: bundled mytemplate.sty defines \F/\eps/\sig/… → all
  // undefined under the fixture). Used by tests/contrib/hw.tex.
  ("lxtesttemplate", "sty", mytemplate_sty::load_definitions),
  // ar5iv-bindings ports
  // The AISTATS family (aistats_sty.rs): `aistats` answers the years the versioned fallback strips to it
  // (aistats2012.sty, aistats2014.sty … aistats2027.sty), `aistats2026` by name as before, and the 2010-2011 templates
  // by their own names, which keep a letter after the digits (aistats2e.sty: 1003.0024, 1302.5134, 1302.4922's
  // `format/aistats2e`; its margin variant aistats2eM.sty: 1202.1568).
  // AAAI's styles (aaai_sty.rs): `aaai` answers aaai.sty and the years the versioned fallback strips to it.
  ("aaai", "sty", aaai_sty::load_definitions),
  // ACL's styles (acl_sty.rs), each family by the name the versioned fallback strips its years to.
  ("acl", "sty", acl_sty::load_definitions),
  ("coling", "sty", acl_sty::load_definitions),
  ("conll", "sty", acl_sty::load_definitions),
  ("eacl", "sty", acl_sty::load_definitions),
  ("emnlp", "sty", acl_sty::load_definitions),
  ("emnlp-ijcnlp", "sty", acl_sty::load_definitions),
  ("naacl", "sty", acl_sty::load_definitions),
  ("naaclhlt", "sty", acl_sty::load_definitions),
  ("tacl", "sty", acl_sty::load_definitions),
  // The 1994-2000 ACL and COLING styles (aclap_sty.rs): one binding, under each name.
  ("aclap", "sty", aclap_sty::load_definitions),
  ("colacl", "sty", aclap_sty::load_definitions),
  ("colap", "sty", aclap_sty::load_definitions),
  ("eaclap", "sty", aclap_sty::load_definitions),
  // The NIPS style's descendants (iclr_sty.rs), each family by the name the versioned fallback strips its years to.
  ("iclr", "sty", iclr_sty::load_definitions),
  ("tmlr", "sty", iclr_sty::load_definitions),
  ("corl", "sty", iclr_sty::load_definitions),
  ("nips", "sty", iclr_sty::load_definitions),
  // USENIX's styles (usenix_sty.rs): usenix.sty and the versions the fallback strips to it.
  ("usenix", "sty", usenix_sty::load_definitions),
  (
    "siamproceedings",
    "sty",
    siamproceedings_sty::load_definitions,
  ),
  ("gtpart", "cls", gtpart_cls::load_definitions),
  ("aistats", "sty", aistats_sty::load_definitions),
  ("aistats2026", "sty", aistats_sty::load_definitions),
  ("aistats2e", "sty", aistats_sty::load_definitions),
  ("aistats2eM", "sty", aistats_sty::load_definitions),
  (
    "algpseudocodex",
    "sty",
    algpseudocodex_sty::load_definitions,
  ),
  ("aliascnt", "sty", aliascnt_sty::load_definitions),
  // No Perl binding; force-raw-load apxproof.sty in all configs so its
  // biblatex citation wiring runs even in bare mode (see apxproof_sty.rs).
  ("apxproof", "sty", apxproof_sty::load_definitions),
  ("arabtex", "sty", arabtex_sty::load_definitions),
  ("ascmac", "sty", ascmac_sty::load_definitions),
  ("autonum", "sty", autonum_sty::load_definitions),
  ("bussproofs", "sty", bussproofs_sty::load_definitions),
  ("capt-of", "sty", capt_of_sty::load_definitions),
  ("centernot", "sty", centernot_sty::load_definitions),
  ("chngpage", "sty", chngpage_sty::load_definitions),
  ("collcell", "sty", collcell_sty::load_definitions),
  ("colortab", "sty", colortab_sty::load_definitions),
  ("colortab", "tex", colortab_tex::load_definitions),
  ("commath", "sty", commath_sty::load_definitions),
  // No Perl binding (issue #347): cprotect's file round-trip is replaced by
  // `\scantokens`. See cprotect_sty.rs.
  ("cprotect", "sty", cprotect_sty::load_definitions),
  ("crckapb", "sty", crckapb_sty::load_definitions),
  ("crossreftools", "sty", crossreftools_sty::load_definitions),
  ("cuted", "sty", cuted_sty::load_definitions),
  ("colt2024", "cls", colt2024_cls::load_definitions),
  ("colt2025", "cls", colt2024_cls::load_definitions),
  ("colt2026", "cls", colt2024_cls::load_definitions),
  // Sibling PMLR proceedings classes bundled by authors: byte-identical to
  // colt202x in the load-shape (`\LoadClass[pmlr]{jmlr}` + a `\coltauthor`
  // `\newcommand`). Witnesses: l4dc2026 = 2605.22207, neus2025 = 2605.05795.
  ("l4dc2026", "cls", colt2024_cls::load_definitions),
  ("neus2025", "cls", colt2024_cls::load_definitions),
  ("midl", "cls", midl_cls::load_definitions),
  ("hld", "cls", hld_cls::load_definitions),
  ("czjphys", "cls", czjphys_cls::load_definitions),
  ("daj", "cls", daj_cls::load_definitions),
  (
    "dmtcs-episciences",
    "cls",
    dmtcs_episciences_cls::load_definitions,
  ),
  ("dblfloatfix", "sty", dblfloatfix_sty::load_definitions),
  ("deluxe", "sty", deluxe_sty::load_definitions),
  ("abntex2cite", "sty", abntex2cite_sty::load_definitions),
  ("bfhlayout", "sty", bfhlayout_sty::load_definitions),
  ("imakeidx", "sty", imakeidx_sty::load_definitions),
  ("showidx", "sty", showidx_sty::load_definitions),
  ("splitidx", "sty", splitidx_sty::load_definitions),
  ("jurabib", "sty", jurabib_sty::load_definitions),
  ("tex-label", "sty", tex_label_sty::load_definitions),
  ("derivative", "sty", derivative_sty::load_definitions),
  ("dgruyter", "sty", dgruyter_sty::load_definitions),
  ("diagrams", "sty", diagrams_sty::load_definitions),
  ("directory", "sty", directory_sty::load_definitions),
  ("figbib", "sty", figbib_sty::load_definitions),
  ("fontawesome", "sty", fontawesome_sty::load_definitions),
  ("fontawesome5", "sty", fontawesome5_sty::load_definitions),
  ("fp", "sty", fp_sty::load_definitions),
  ("fullname", "sty", fullname_sty::load_definitions),
  (
    "glyphtounicode",
    "tex",
    glyphtounicode_tex::load_definitions,
  ),
  ("hepnames", "sty", hepnames_sty::load_definitions),
  ("hepparticles", "sty", hepparticles_sty::load_definitions),
  ("jpc", "sty", jpc_sty::load_definitions),
  ("kapproc", "cls", kapproc_cls::load_definitions),
  ("kao", "sty", kao_sty::load_definitions),
  ("kbordermatrix", "sty", kbordermatrix_sty::load_definitions),
  ("kluwer", "cls", kluwer_cls::load_definitions),
  ("kotexutf", "sty", kotexutf_sty::load_definitions),
  ("lanlmac", "tex", lanlmac_tex::load_definitions),
  ("latexmlman", "sty", latexmlman_sty::load_definitions),
  ("letltxmacro", "sty", letltxmacro_sty::load_definitions),
  ("ltluatex", "tex", ltluatex_tex::load_definitions),
  ("ltxdockit", "cls", ltxdockit_cls::load_definitions),
  ("luacode", "sty", luacode_sty::load_definitions),
  ("piton", "sty", piton_sty::load_definitions),
  ("unicode-math", "sty", unicode_math_sty::load_definitions),
  ("luatexbase", "sty", luatexbase_sty::load_definitions),
  ("nccmath", "sty", nccmath_sty::load_definitions),
  ("needspace", "sty", needspace_sty::load_definitions),
  ("nlctuserguide", "sty", nlctuserguide_sty::load_definitions),
  ("phyzzx", "plus", phyzzx_plus::load_definitions),
  ("phyzzx", "tex", phyzzx_tex::load_definitions),
  ("pinlabel", "sty", pinlabel_sty::load_definitions),
  ("program", "sty", program_sty::load_definitions),
  (
    "projlib-author",
    "sty",
    projlib_author_sty::load_definitions,
  ),
  ("quotchap", "sty", quotchap_sty::load_definitions),
  (
    "underscore-ltx",
    "sty",
    underscore_ltx_sty::load_definitions,
  ),
  ("versonotes", "sty", versonotes_sty::load_definitions),
  ("clefval", "sty", clefval_sty::load_definitions),
  ("scrlfile", "sty", scrlfile_sty::load_definitions),
  ("scrbase", "sty", scrbase_sty::load_definitions),
  ("scrkbase", "sty", scrkbase_sty::load_definitions),
  ("scrlogo", "sty", scrlogo_sty::load_definitions),
  ("tocbasic", "sty", tocbasic_sty::load_definitions),
  ("scrpage", "sty", scrpage_sty::load_definitions),
  ("scrpage2", "sty", scrpage2_sty::load_definitions),
  ("stix2", "sty", stix2_sty::load_definitions),
  ("stix", "sty", stix_sty::load_definitions),
  ("svg-extract", "sty", svg_extract_sty::load_definitions),
  ("tipa", "sty", tipa_sty::load_definitions),
  ("tkz-euclide", "sty", tkz_euclide_sty::load_definitions),
  ("tlp", "cls", tlp_cls::load_definitions),
  ("axessibility", "sty", axessibility_sty::load_definitions),
  ("biblatex", "sty", biblatex_sty::load_definitions),
  ("breqn", "sty", breqn_sty::load_definitions),
  ("catchfile", "sty", catchfile_sty::load_definitions),
  ("changepage", "sty", changepage_sty::load_definitions),
  ("CJK", "sty", cjk_sty::load_definitions),
  ("CJKutf8", "sty", cjkutf8_sty::load_definitions),
  ("cmcal", "sty", cmcal_sty::load_definitions),
  ("datetime2", "sty", datetime2_sty::load_definitions),
  ("datetime", "sty", datetime_sty::load_definitions),
  ("ecrc", "sty", ecrc_sty::load_definitions),
  ("emlines", "sty", emlines_sty::load_definitions),
  ("epsbox", "sty", epsbox_sty::load_definitions),
  ("hypdestopt", "sty", hypdestopt_sty::load_definitions),
  ("hyphenat", "sty", hyphenat_sty::load_definitions),
  ("l3draw", "sty", l3draw_sty::load_definitions),
  ("lettrine", "sty", lettrine_sty::load_definitions),
  ("libertine", "sty", libertine_sty::load_definitions),
  ("ltablex", "sty", ltablex_sty::load_definitions),
  ("MnSymbol", "sty", mnsymbol_sty::load_definitions),
  ("mssymb", "tex", mssymb_tex::load_definitions),
  ("oldgerm", "sty", oldgerm_sty::load_definitions),
  ("rotfloat", "sty", rotfloat_sty::load_definitions),
  ("tabls", "sty", tabls_sty::load_definitions),
  ("chemnum", "sty", chemnum_sty::load_definitions),
  ("JINST", "cls", jinst_cls::load_definitions),
  // jcappub (JCAP) and jinstpub (JINST) are SISSA/IOP's siblings of jheppub (JHEP), with its accumulating
  // `\author[affil]{name}` + `\affiliation` + `\emailAdd` + `\keywords`/`\acknowledgments` frontmatter: each binding
  // loads jheppub's and adds its own. Perl has no binding for either. Without one, jcappub's `\author`s fell through
  // to article's (which overwrites), truncating the list to the last author, and `\affiliation`/`\emailAdd` were
  // undefined: html_feedback #6884, witness arXiv 2404.03569 (63 authors, previously 1); its own journal
  // abbreviations ride along (jcappub_sty.rs). jinstpub read raw left the affiliations an itemize (2006.05543,
  // 2303.10224; jinstpub_sty.rs).
  ("jcappub", "sty", jcappub_sty::load_definitions),
  ("jinstpub", "sty", jinstpub_sty::load_definitions),
  ("CECS", "cls", cecs_cls::load_definitions),
  ("compositio", "cls", compositio_cls::load_definitions),
  ("copernicus", "cls", copernicus_cls::load_definitions),
  ("alggeom", "cls", alggeom_cls::load_definitions),
  ("moduli", "cls", moduli_cls::load_definitions),
  ("hha", "cls", hha_cls::load_definitions),
  // Journal styles not in TeX Live: EPL, A&A's LaTeX 2.09 style (bound as the class it stands for), OSA
  ("epl2", "cls", epl_cls::load_definitions),
  ("epl", "cls", epl_cls::load_definitions),
  ("l-aa", "cls", l_aa_cls::load_definitions),
  ("l-aa-ps", "cls", l_aa_cls::load_definitions),
  ("laa", "cls", l_aa_cls::load_definitions),
  ("opex3", "sty", osa_journal_sty::opex3_sty::load_definitions),
  ("ol2", "sty", osa_journal_sty::ol2_sty::load_definitions),
  (
    "osajnl",
    "sty",
    osa_journal_sty::osajnl_sty::load_definitions,
  ),
  (
    "osajnl2",
    "sty",
    osa_journal_sty::osajnl2_sty::load_definitions,
  ),
  // World Scientific's proceedings styles, LaTeX 2.09 options of `article`, not in TeX Live
  ("sprocl", "sty", ws_procl_sty::sprocl_sty::load_definitions),
  ("mprocl", "sty", ws_procl_sty::mprocl_sty::load_definitions),
  ("stwol", "sty", ws_procl_sty::stwol_sty::load_definitions),
  ("jhrs", "cls", jhrs_cls::load_definitions),
  ("jcm", "cls", jcm_cls::load_definitions),
  ("pasa", "cls", pasa_cls::load_definitions),
  ("bxjsarticle", "cls", bxjsarticle_cls::load_definitions),
  ("bxjsbook", "cls", bxjsbook_cls::load_definitions),
  ("bxjsreport", "cls", bxjsreport_cls::load_definitions),
  ("bxjsslide", "cls", bxjsslide_cls::load_definitions),
  ("jpconf", "cls", jpconf_cls::load_definitions),
  ("bmcart", "cls", bmcart_cls::load_definitions),
  ("pasj00", "cls", pasj00_cls::load_definitions),
  ("pasj01", "cls", pasj01_cls::load_definitions),
  ("pasj02", "cls", pasj02_cls::load_definitions),
  ("pax", "sty", pax_sty::load_definitions),
  ("figcaps", "sty", figcaps_sty::load_definitions),
  ("rccol", "sty", rccol_sty::load_definitions),
  ("refstyle", "sty", refstyle_sty::load_definitions),
  ("envmath", "sty", envmath_sty::load_definitions),
  ("pst-all", "sty", pst_all_sty::load_definitions),
  ("pst-pdf", "sty", pst_pdf_sty::load_definitions),
  ("pst-plot", "sty", pst_plot_sty::load_definitions),
  ("pst-plot", "tex", pst_plot_tex::load_definitions),
  ("savetrees", "sty", savetrees_sty::load_definitions),
  ("scicite", "sty", scicite_sty::load_definitions),
  ("setstack", "sty", setstack_sty::load_definitions),
  // NOTE: extsizes classes (extarticle / extbook / extreport / extletter /
  // extproc) are intentionally NOT bound. Perl LaTeXML ships no binding for
  // them, so `\documentclass{extbook}` falls through to OmniBus.cls.ltxml —
  // which is essential for the book-like members: OmniBus's
  // `DefAutoload('thechapter', 'book.cls.ltxml')` defines `\thechapter` on
  // first use of `\chapter`. The previous Rust-only `extarticle_cls.rs` stub
  // routed ALL five to plain `article` (no chapter counter), so extbook /
  // extreport errored with `\thechapter` undefined where Perl was clean.
  // Witness arXiv:1904.08040 (`\documentclass[14pt,oneside,english]{extbook}`).
  // See memory `project_keywords_env_binding_less_cls`: delete the stub,
  // let OmniBus do what it does in Perl. `elife.cls`/`pnas-new.cls` bindings
  // `\LoadClass{extarticle}`, which now likewise resolves via OmniBus (an
  // article-base superset), preserving their article-like layout.
  ("scrartcl", "cls", scrartcl_cls::load_definitions),
  ("scrbook", "cls", scrbook_cls::load_definitions),
  ("scrreprt", "cls", scrreprt_cls::load_definitions),
  // mhchem-manual / chemistry-document long tail (raw-load real .sty where
  // installed; OmniBus-stub the .cls). See the per-module docs for the
  // Perl-parity rationale (Perl ships no binding for any of these).
  ("fancyvrb-ex", "sty", fancyvrb_ex_sty::load_definitions),
  ("rsphrase", "sty", rsphrase_sty::load_definitions),
  ("robustindex", "sty", robustindex_sty::load_definitions),
  ("hpstatement", "sty", hpstatement_sty::load_definitions),
  ("tgpagella", "sty", tgpagella_sty::load_definitions),
  ("sourcecodepro", "sty", sourcecodepro_sty::load_definitions),
  ("AlegreyaSans", "sty", alegreyasans_sty::load_definitions),
  ("tabularray", "sty", tabularray_sty::load_definitions),
  ("wacv", "sty", cvpr_sty::load_definitions),
  ("widetext", "sty", widetext_sty::load_definitions),
  ("wrapft", "sty", wrapft_sty::load_definitions),
  ("xwatermark", "sty", xwatermark_sty::load_definitions),
  (
    "scrlayer-scrpage",
    "sty",
    scrlayer_scrpage_sty::load_definitions,
  ),
  ("scrlayer", "sty", scrlayer_sty::load_definitions),
  ("tocloft", "sty", tocloft_sty::load_definitions),
  ("typearea", "sty", typearea_sty::load_definitions),
  ("assoccnt", "sty", assoccnt_sty::load_definitions),
  ("hvfloat", "sty", hvfloat_sty::load_definitions),
  ("ifoddpage", "sty", ifoddpage_sty::load_definitions),
  ("nmbib", "sty", nmbib_sty::load_definitions),
  ("gauss", "sty", gauss_sty::load_definitions),
  ("phy-ab.braket", "sty", phy_ab_braket_sty::load_definitions),
  ("schooldocs", "sty", schooldocs_sty::load_definitions),
  ("tagpdf", "sty", tagpdf_sty::load_definitions),
  ("textpos", "sty", textpos_sty::load_definitions),
  ("ijsra", "cls", ijsra_cls::load_definitions),
  ("multibbl", "sty", multibbl_sty::load_definitions),
  ("multibib", "sty", multibib_sty::load_definitions),
  ("nomentbl", "sty", nomentbl_sty::load_definitions),
  ("titleps", "sty", titleps_sty::load_definitions),
  ("xkeymask", "sty", xkeymask_sty::load_definitions),
  ("ltxtable", "sty", ltxtable_sty::load_definitions),
  ("xltabular", "sty", xltabular_sty::load_definitions),
  ("xr", "sty", xr_sty::load_definitions),
  ("xr-hyper", "sty", xr_sty::load_definitions),
  ("ar5iv", "sty", ar5iv_sty::load_definitions),
  (
    "aligned-overset",
    "sty",
    aligned_overset_sty::load_definitions,
  ),
  ("animate", "sty", animate_sty::load_definitions),
  ("arxbj", "cls", arxbj_cls::load_definitions),
  ("autobreak", "sty", autobreak_sty::load_definitions),
  // Paper-BUNDLED styles, so both bindings hand control straight back to the
  // paper's own file whenever raw style loading is on; they only fill the
  // frontmatter gap in bare mode. See arxiv_sty.rs for the rationale.
  ("arxiv", "sty", arxiv_sty::load_definitions),
  ("PRIMEarxiv", "sty", primearxiv_sty::load_definitions),
  ("arydshln", "sty", arydshln_sty::load_definitions),
  ("autofe", "sty", autofe_sty::load_definitions),
  ("changes", "sty", changes_sty::load_definitions),
  ("diagrams", "tex", diagrams_tex::load_definitions),
  ("equations", "sty", equations_sty::load_definitions),
  // (the same file under an older name, `\documentstyle[12pt,equation]`: hep-ph9407210 prints its header)
  ("equation", "sty", equations_sty::load_definitions),
  ("eso-pic", "sty", eso_pic_sty::load_definitions),
  ("forest", "sty", forest_sty::load_definitions),
  ("harvmac", "tex", harvmac_tex::load_definitions),
  ("mciteplus", "sty", mciteplus_sty::load_definitions),
  ("backref", "sty", backref_sty::load_definitions),
  ("bibentry", "sty", bibentry_sty::load_definitions),
  ("bicaption", "sty", bicaption_sty::load_definitions),
  ("ccaption", "sty", ccaption_sty::load_definitions),
  ("cclayout", "sty", cclayout_sty::load_definitions),
  ("caption2", "sty", caption2_sty::load_definitions),
  ("curve2e", "sty", curve2e_sty::load_definitions),
  ("dhucs", "sty", dhucs_sty::load_definitions),
  ("marginfix", "sty", marginfix_sty::load_definitions),
  ("mathpartir", "sty", mathpartir_sty::load_definitions),
  ("nag", "sty", nag_sty::load_definitions),
  ("oldlfont", "sty", oldlfont_sty::load_definitions),
  ("titleref", "sty", titleref_sty::load_definitions),
  ("theoremref", "sty", theoremref_sty::load_definitions),
  ("mdframed", "sty", mdframed_sty::load_definitions),
  ("memoir", "cls", memoir_cls::load_definitions),
  ("mhchem", "sty", mhchem_sty::load_definitions),
  ("minted", "sty", minted_sty::load_definitions),
  ("morefloats", "sty", morefloats_sty::load_definitions),
  ("nicematrix", "sty", nicematrix_sty::load_definitions),
  ("pb-diagram", "sty", pb_diagram_sty::load_definitions),
  ("pdfcomment", "sty", pdfcomment_sty::load_definitions),
  ("footnpag", "sty", footnpag_sty::load_definitions),
  ("perpage", "sty", perpage_sty::load_definitions),
  ("aamas", "cls", aamas_cls::load_definitions),
  ("apa", "cls", apa_cls::load_definitions),
  ("apa6", "cls", apa6_cls::load_definitions),
  ("apa7", "cls", apa7_cls::load_definitions),
  ("amsdtx", "cls", amsdtx_cls::load_definitions),
  ("amsldoc", "cls", amsldoc_cls::load_definitions),
  ("an", "cls", an_cls::load_definitions),
  ("achemso", "cls", achemso_cls::load_definitions),
  (
    "agujournal2019",
    "cls",
    agujournal2019_cls::load_definitions,
  ),
  ("agutexSI2019", "cls", agujournal2019_cls::load_definitions),
  ("aero", "cls", aero_cls::load_definitions),
  ("aguplus", "cls", aguplus_cls::load_definitions),
  ("aomart", "cls", aomart_cls::load_definitions),
  ("apacite", "sty", apacite_sty::load_definitions),
  ("theapa", "sty", theapa_sty::load_definitions),
  ("appolb", "cls", appolb_cls::load_definitions),
  ("asme2ej", "cls", asme2ej_cls::load_definitions),
  ("autart", "cls", autart_cls::load_definitions),
  ("bmvc2k", "cls", bmvc2k_cls::load_definitions),
  (
    "bytedance_seed",
    "cls",
    bytedance_seed_cls::load_definitions,
  ),
  ("cas-dc", "cls", cas_dc_cls::load_definitions),
  ("cas-sc", "cls", cas_dc_cls::load_definitions),
  ("ceurart", "cls", ceurart_cls::load_definitions),
  ("chemformula", "sty", chemformula_sty::load_definitions),
  ("doclicense", "sty", doclicense_sty::load_definitions),
  ("cimart", "cls", cimart_cls::load_definitions),
  ("cimento", "cls", cimento_cls::load_definitions),
  ("circledsteps", "sty", circledsteps_sty::load_definitions),
  ("vgtc", "cls", vgtc_cls::load_definitions),
  ("vmsta", "cls", vmsta_cls::load_definitions),
  ("webofc", "cls", webofc_cls::load_definitions),
  ("entics", "cls", entics_cls::load_definitions),
  ("entcs", "cls", entics_cls::load_definitions),
  (
    "cjs-rcs-article",
    "cls",
    cjs_rcs_article_cls::load_definitions,
  ),
  (
    "colm2025_conference",
    "sty",
    colm2025_conference_sty::load_definitions,
  ),
  // The COLM family: colm2024_conference, colm2024_arxiv, colm2026_conference reach it through the versioned fallback
  // (2404.05892, 2404.07921, 2406.07546, 2605.21807, 2608.09164).
  ("colm", "sty", colm2025_conference_sty::load_definitions),
  ("cvpr", "sty", cvpr_sty::load_definitions),
  ("cvpr2023", "sty", cvpr_sty::load_definitions),
  ("cvpr2024", "sty", cvpr_sty::load_definitions),
  ("cvpr2025", "sty", cvpr_sty::load_definitions),
  ("combine", "cls", combine_cls::load_definitions),
  ("tac", "cls", tac_cls::load_definitions),
  ("uiucthesis", "cls", uiucthesis_cls::load_definitions),
  ("ecai", "cls", ecai_cls::load_definitions),
  ("edpsmath", "cls", edpsmath_cls::load_definitions),
  ("egpubl", "cls", egpubl_cls::load_definitions),
  ("ejpecp", "cls", ejpecp_cls::load_definitions),
  ("elife", "cls", elife_cls::load_definitions),
  ("examdesign", "cls", examdesign_cls::load_definitions),
  ("fairmeta", "cls", fairmeta_cls::load_definitions),
  // ragslab.sty, a package on `article` whose title API mirrors fairmeta's (ragslab_sty.rs).
  ("ragslab", "sty", ragslab_sty::load_definitions),
  ("fcs", "cls", fcs_cls::load_definitions),
  ("brief", "cls", brief_cls::load_definitions),
  ("g-brief", "cls", g_brief_cls::load_definitions),
  ("lni", "cls", lni_cls::load_definitions),
  ("beilstein", "cls", beilstein_cls::load_definitions),
  ("g-brief2", "cls", g_brief2_cls::load_definitions),
  ("getfiledate", "sty", getfiledate_sty::load_definitions),
  ("gretsi", "cls", gretsi_cls::load_definitions),
  ("IEEEapm", "cls", ieeeaerospace_cls::load_definitions),
  ("IEEEoj", "cls", ieeeoj_cls::load_definitions),
  ("IEEEtai", "cls", ieeeaerospace_cls::load_definitions),
  ("IEEEojcsys", "cls", ieeeojcsys_cls::load_definitions),
  ("ifacconf", "cls", ifacconf_cls::load_definitions),
  ("IEEEtaes", "cls", ieeetaes_cls::load_definitions),
  ("iccv", "sty", iccv_sty::load_definitions),
  ("iccvw", "sty", iccv_sty::load_definitions),
  ("ieeeaccess", "cls", ieeeaccess_cls::load_definitions),
  (
    "IEEEAerospaceCLS",
    "cls",
    ieeeaerospace_cls::load_definitions,
  ),
  ("ieeecolor", "cls", ieeecolor_cls::load_definitions),
  ("imsart", "cls", imsart_cls::load_definitions),
  ("imsart", "sty", imsart_sty::load_definitions),
  ("informs", "cls", informs_cls::load_definitions),
  ("interact", "cls", interact_cls::load_definitions),
  ("iucr", "cls", iucr_cls::load_definitions),
  // Interspeech20YY.cls resolve here by version-suffix stripping (find_file_fallback).
  ("Interspeech", "cls", interspeech_cls::load_definitions),
  ("ieeetj", "cls", ieeetj_cls::load_definitions),
  ("atlasdoc", "cls", atlasdoc_cls::load_definitions),
  ("MRM", "cls", mrm_cls::load_definitions),
  ("nic-series", "cls", nicseries_cls::load_definitions),
  ("czipreprint", "cls", czipreprint_cls::load_definitions),
  ("spconf", "sty", spconf_sty::load_definitions),
  ("spotcolor", "sty", spotcolor_sty::load_definitions),
  ("NJDnatbib", "sty", njdnatbib_sty::load_definitions),
  ("bmvc2k_natbib", "sty", bmvc2k_natbib_sty::load_definitions),
  ("ws-rv-har", "sty", ws_rv_har_sty::load_definitions),
  ("paspconf", "sty", paspconf_sty::load_definitions),
  ("INTERSPEECH2021", "sty", interspeech_sty::load_definitions),
  ("INTERSPEECH2022", "sty", interspeech_sty::load_definitions),
  ("INTERSPEECH2023", "sty", interspeech_sty::load_definitions),
  ("clear2025", "cls", clear2025_cls::load_definitions),
  ("jabbrv", "sty", jabbrv_sty::load_definitions),
  ("jair", "sty", jair_sty::load_definitions),
  ("jgcc", "cls", jgcc_cls::load_definitions),
  ("jfm", "cls", jfm_cls::load_definitions),
  ("jmlr", "cls", jmlr_cls::load_definitions),
  ("jmlr2e", "sty", jmlr2e_sty::load_definitions),
  ("jmlr2e_preprint", "sty", jmlr2e_sty::load_definitions),
  ("latexrelease", "sty", latexrelease_sty::load_definitions),
  (
    "knittingpattern",
    "cls",
    knittingpattern_cls::load_definitions,
  ),
  ("lipics", "cls", lipics_cls::load_definitions),
  ("lipics-v2019", "cls", lipics_cls::load_definitions),
  ("lipics-v2021", "cls", lipics_cls::load_definitions),
  ("lipics-v2024", "cls", lipics_cls::load_definitions),
  // OASIcs' classes are lipics-v2019's and lipics-v2021's with the series renamed (oasics-v2021.cls, 2107.00761).
  ("oasics-v2019", "cls", lipics_cls::load_definitions),
  ("oasics-v2021", "cls", lipics_cls::load_definitions),
  ("ltnews", "cls", ltnews_cls::load_definitions),
  (
    "resphilosophica",
    "cls",
    resphilosophica_cls::load_definitions,
  ),
  ("lmcs", "cls", lmcs_cls::load_definitions),
  ("eptcs", "cls", eptcs_cls::load_definitions),
  ("mdpi", "cls", mdpi_cls::load_definitions),
  ("Definitions/mdpi", "cls", mdpi_cls::load_definitions),
  ("modernposter", "cls", modernposter_cls::load_definitions),
  ("nature-pre", "cls", nature_pre_cls::load_definitions),
  ("nature_mod", "cls", nature_pre_cls::load_definitions),
  ("newpxmath", "sty", newpxmath_sty::load_definitions),
  ("bidi", "sty", bidi_sty::load_definitions),
  ("mathspec", "sty", mathspec_sty::load_definitions),
  ("xeCJK", "sty", xecjk_sty::load_definitions),
  ("openmoss", "cls", openmoss_cls::load_definitions),
  (
    "optica-article",
    "cls",
    optica_article_cls::load_definitions,
  ),
  ("rasti", "cls", rasti_cls::load_definitions),
  ("rmaa", "cls", rmaa_cls::load_definitions),
  (
    "oup-authoring-template",
    "cls",
    oup_authoring_template_cls::load_definitions,
  ),
  ("ptephy_v1", "cls", ptephy_cls::load_definitions),
  ("ptephy_v2", "cls", ptephy_cls::load_definitions),
  ("ptephy", "cls", ptephy_cls::load_definitions),
  ("pnas-new", "cls", pnas_new_cls::load_definitions),
  ("siamart", "cls", siamart_cls::load_definitions),
  ("siamonline", "cls", siamart_cls::load_definitions),
  ("sagej", "cls", sagej_cls::load_definitions),
  // SciPost: intentionally unregistered. Perl ships no SciPost.cls.ltxml; it
  // raw-loads the paper-supplied SciPost.cls (not in TeX Live), whose own
  // \RequirePackage{physics,amsmath,amssymb,caption,subcaption,...} are picked
  // up by the deps-scan — so Dirac notation etc. still bind. The old stub
  // force-loaded `physics` for EVERY SciPost-prefixed class, including
  // author-modified SciPostMod.cls (which loads no physics): physics' \op then
  // clobbered the author's \newcommand{\op}{\mathcal{O}} → "Missing
  // sub/superscript argument" (1810.05151, Perl 0). Raw-load matches Perl for
  // both the stock class (physics loaded) and Mod variants (not). Task #273.
  ("SCIS2024", "cls", scis2024_cls::load_definitions),
  ("siamltex", "cls", siamltex_cls::load_definitions),
  ("semantic", "sty", semantic_sty::load_definitions),
  ("sigma", "cls", sigma_cls::load_definitions),
  ("silence", "sty", silence_sty::load_definitions),
  ("selfevolagent", "cls", selfevolagent_cls::load_definitions),
  ("smc_ieeeconf", "cls", smc_ieeeconf_cls::load_definitions),
  ("sn-jnl", "cls", sn_jnl_cls::load_definitions),
  ("smfart", "cls", smfart_cls::load_definitions),
  ("solarphysics", "cls", solarphysics_cls::load_definitions),
  ("bullsrsl", "cls", bullsrsl_cls::load_definitions),
  ("els-mrw", "cls", els_mrw_cls::load_definitions),
  ("geophysics", "cls", geophysics_cls::load_definitions),
  ("memsait", "sty", memsait_sty::load_definitions),
  ("BSAXPwork", "sty", memsait_sty::load_definitions),
  ("BSAXwork", "sty", memsait_sty::load_definitions),
  ("AGILEpsr", "sty", memsait_sty::load_definitions),
  ("agile7th", "sty", memsait_sty::load_definitions),
  ("BZpap", "sty", memsait_sty::load_definitions),
  ("spie", "cls", spie_cls::load_definitions),
  ("svproc", "cls", svproc_cls::load_definitions),
  ("uai2025", "cls", uai2025_cls::load_definitions),
  ("WileyASNA-v1", "cls", wileyasna_cls::load_definitions),
  (
    "WileyMSP-template",
    "cls",
    wileymsp_template_cls::load_definitions,
  ),
  ("WileyNJD-v1", "cls", wileynjd_cls::load_definitions),
  ("WileyNJD-v2", "cls", wileynjd_cls::load_definitions),
  ("WileyNJDv5", "cls", wileynjd_cls::load_definitions),
  ("wileyNJDv5", "cls", wileynjd_cls::load_definitions),
  ("wlpeerj", "cls", wlpeerj_cls::load_definitions),
  ("svn-multi", "sty", svn_multi_sty::load_definitions),
  ("svninfo", "sty", svninfo_sty::load_definitions),
  ("srdp-tables", "sty", srdp_tables_sty::load_definitions),
  ("tabu", "sty", tabu_sty::load_definitions),
  ("tabularht", "sty", tabularht_sty::load_definitions),
  ("ucs", "sty", ucs_sty::load_definitions),
  ("updatemarks", "sty", updatemarks_sty::load_definitions),
  ("ut-thesis", "cls", ut_thesis_cls::load_definitions),
  ("uspatent", "cls", uspatent_cls::load_definitions),
  ("ws-p8-50x6-00", "cls", ws_p8_50x6_00_cls::load_definitions),
  ("ws-ijgmmp", "cls", ws_journal_cls::load_definitions),
  ("ws-ijmpd", "cls", ws_journal_cls::load_definitions),
  ("ws-ijmpa", "cls", ws_journal_cls::load_definitions),
  ("ws-ijmpb", "cls", ws_journal_cls::load_definitions),
  ("ws-ijmpc", "cls", ws_journal_cls::load_definitions),
  ("ws-ijmpe", "cls", ws_journal_cls::load_definitions),
  ("ws-mplb", "cls", ws_journal_cls::load_definitions),
  ("ws-mpla", "cls", ws_journal_cls::load_definitions),
  ("ws-rv9x6", "cls", ws_procs_cls::load_definitions),
  ("ws-procs9x6", "cls", ws_procs_cls::load_definitions),
  ("ws-procs961x669", "cls", ws_procs_cls::load_definitions),
  ("zref-clever", "sty", zref_clever_sty::load_definitions),
  ("zref-perpage", "sty", zref_perpage_sty::load_definitions),
];

/// Runtime lookup: route `filename` (e.g. `"MnSymbol.sty"`) through its
/// compiled `load_definitions` fn, or return `None` when the filename has no
/// registered binding. An entry matches by
/// [`latexml_core::state::binding_entry_matches`], else its ASCII-case-insensitive
/// twin, as in `latexml_package::dispatch`. (The former `hobby.code.tex` refusal stub was
/// retired in perfect-kernel batch 54: the real file raw-loads with 0 errors;
/// guard `perfect_kernel_batch54::hobby_code_tex_raw_loads`.)
pub fn dispatch(filename: &str) -> Option<Result<()>> {
  if !filename.contains('.') {
    return None;
  }
  // Strip directory prefix: `\documentclass{Definitions/mdpi}` →
  // basename `mdpi`. Perl Package.pm L2167-2170 (FindFile_fallback)
  // does the same. Without this, paper-bundled classes like
  // `Definitions/mdpi.cls` miss the registered binding and cascade.
  // See latexml_package::dispatch.
  let base_only = filename
    .rsplit_once(['/', '\\'])
    .map_or(filename, |(_, b)| b);
  // Perl pathname_find L383-389: strict-case first, case-insensitive fallback (ASCII only, OD #1280)
  // (matches `\documentclass{jhep}` against `JHEP.cls.ltxml`-style entries).
  // See latexml_package::dispatch for the parallel comment.
  BINDINGS
    .iter()
    .find(|(name, extension, _)| matches_entry(filename, name, extension))
    .or_else(|| {
      BINDINGS
        .iter()
        .find(|(name, extension, _)| matches_entry(base_only, name, extension))
    })
    .or_else(|| {
      BINDINGS
        .iter()
        .find(|(name, extension, _)| matches_entry_nocase(filename, name, extension))
    })
    .or_else(|| {
      BINDINGS
        .iter()
        .find(|(name, extension, _)| matches_entry_nocase(base_only, name, extension))
    })
    .map(|(name, extension, loader)| {
      // K1 provenance: a binding's own definitions are `Binding`; a `.pool`
      // entry is a pool; a binding a fallback class requires stays part of its
      // guess, `Fallback` (`input_definitions`), and one a binding borrows stays
      // `Borrowed` (`require_package_borrowed`).
      use ::latexml_core::definition::origin::{DefinitionOrigin, current_origin, with_origin};
      let origin = if *extension == "pool" {
        DefinitionOrigin::Pool
      } else if matches!(
        current_origin(),
        DefinitionOrigin::Fallback | DefinitionOrigin::Borrowed
      ) {
        current_origin()
      } else {
        DefinitionOrigin::Binding
      };
      // (the frontmatter observer notes the binding whose load defines `\author`, its conventions' key; under its
      // shadow switch only: OXIDIZED_DESIGN_DIVERGENCES #837 — jpconf, jcappub, jinstpub are contrib bindings)
      let siblings = BINDINGS
        .iter()
        .filter(|(_, ext, other)| ext == extension && std::ptr::fn_addr_eq(*other, *loader))
        .map(|(other, ..)| *other);
      load_once(name, extension, siblings, || {
        ::latexml_engine::base_utilities::note_binding_load(name, extension, || {
          with_origin(origin, loader)
        })
      })
    })
    // biblatex style/variant packages (`biblatex-chicago`, `biblatex-apa`,
    // `biblatex-ieee`, `biblatex-nature`, `biblatex-science`, `biblatex-mla`,
    // `biblatex-phys`, `biblatex-chem`, …) each begin their real `.sty` with
    // `\RequirePackage{biblatex}` and then only *configure* it; the
    // configuration commands (`\DeclareFieldFormat`, `\renewbibmacro`, …) run
    // in the preamble. Without a binding for the variant name, that
    // `\RequirePackage{biblatex}` never happens, so those commands are
    // undefined the moment they are used — before the `\addbibresource`
    // autoload trigger fires — and the whole bibliography collapses (0
    // bibitems). Route every `biblatex-<style>.sty` to the biblatex binding,
    // reproducing the `\RequirePackage{biblatex}` the variant would have done.
    // Perl LaTeXML ships no biblatex binding at all, so this is surpass-Perl,
    // consistent with the existing biblatex contrib. Witness arXiv 2605.11180
    // (`\usepackage[authordate,backend=biber]{biblatex-chicago}` via
    // `biblatex-aer.tex`; html_feedback #6601): `\DeclareFieldFormat`
    // undefined, empty References, before this fallback.
    .or_else(|| {
      let lower = base_only.to_ascii_lowercase();
      (lower.ends_with(".sty")
        && lower.len() > "biblatex-.sty".len()
        && lower.starts_with("biblatex-")
        // no style: it only redefines `\blx@bblfile` to read its `bblfile=`, and loads no biblatex
        && lower != "biblatex-readbbl.sty")
        .then(|| biblatex_sty::load_variant(&lower[..lower.len() - ".sty".len()]))
    })
}

/// The names each binding defines (`own_file::add_binding_definitions`).
pub fn binding_definitions() -> &'static [BindingDefinitions] { DEFINITIONS }

static DEFINITIONS: &[BindingDefinitions] = latexml_codegen::binding_definitions!("src");

/// All registered (name, extension) pairs for this crate's BINDINGS.
/// Mirror of `latexml_package::binding_names`. Consumed by
/// `find_file(notex=true)` to detect compiled-binding existence across
/// all registered extensions (cls/sty/def/pool/code.tex/...). The class
/// names (entries with `ext == "cls"`) flow into `load_class`'s
/// Perl-parity prefix-match fallback via the
/// `state::get_class_binding_names()` filtered view.
pub fn binding_names() -> &'static [(&'static str, &'static str)] {
  use std::sync::OnceLock;
  static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
  NAMES
    .get_or_init(|| {
      BINDINGS
        .iter()
        .map(|(name, ext, _)| (*name, *ext))
        .collect()
    })
    .as_slice()
}

// III. That's all! Run "cargo test" in the latexml_oxide/ root and your binding will be compiled
// and made visible to the main latexml-oxide executable

#[cfg(test)]
mod supported_packages_doc;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn dispatch_matches_multi_dot_package_name() {
    assert!(
      BINDINGS
        .iter()
        .any(|(name, ext, _)| matches_entry("phy-ab.braket.sty", name, ext))
    );
    assert!(BINDINGS.iter().any(|(name, ext, _)| matches_entry_nocase(
      "phy-ab.braket.STY",
      name,
      ext
    )));
  }
}
