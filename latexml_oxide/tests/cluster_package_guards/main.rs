//! Single-shot package / engine regression guards.
//!
//! One test binary (one link unit, for CI economy) whose modules live one
//! per file beside this root: `cluster_package_guards/<module>.rs`. Test
//! paths are `<module>::<test>`, as when the modules were inline. All
//! members are subprocess- or few-conversion tests, so co-locating them in
//! one process stays far under the RSS fuse.

#[path = "../cluster/mod.rs"]
mod cluster;
#[path = "../common/mod.rs"]
mod common;

#[allow(unused_imports)]
pub(crate) use perfect_kernel_batch46::{
  convert, convert_files, convert_files_with, convert_with, convert_with_budget, error_count,
};

mod aastex_contribution_appendix;
mod accent_meaning_robust_shape;
mod acmart_description_aria;
mod aligned_overset_includestyles;
mod amsrefs_case_distinct_keys;
mod bib_field_digest_once;
mod biblatex_fallback_no_cite_loop;
mod bibliography_crossref;
mod bibliography_names_fields;
mod bibref_show;
mod binding_conformance;
mod binding_singletons_56;
mod bindings_batch2;
mod box_primitives;
mod braced_quantity_tail;
mod caption_subtype_hook;
mod case_change_equivalents;
mod cleveref_class_stubs;
mod currsize_default;
mod deferred_load_retry;
mod defplain_skips_blanks_before_brace;
mod doc_changes_index;
mod document_indirection;
mod dump_gate_init;
/// EB1: the shared Error-boundary table, both sides (TeX or Perl errs / the safe twin), each row with its oracle.
mod error_boundary;
mod expanded_protected_brace_hunt;
mod expl3_nested_raw_load_catcodes;
mod fatal_salvages_partial_document;
mod filelist_letter_catcodes;
mod footnote_series;
mod forest_chemnum;
mod frontespizio_inline;
mod graphics_asset_memo;
mod graphics_kpsewhich;
mod graphicx_internals;
mod greek_text;
mod guard_rows;
mod href_edef_loop;
mod href_semiverbatim_loop;
mod hyperlink_bounded;
mod hyperref_colorlinks;
mod ifnextchar_scans;
mod lstinputlisting_range_crlf;
mod lua_state_mirror;
mod luacode_bridge;
mod luatex_babel_api;
mod luatex_direction_scan;
mod luatex_profile;
mod makeindex_allocates_indexfile;
mod memoir_output_streams;
mod natbib_label_dotless_i;
mod neurips_anonymous;
mod newtcblisting_verbatim;
mod nfss_font_state;
mod nicetabular_binding;
mod node_box_append;
mod noexpand_input_ends;
mod nul_byte_input;
mod old_texlive_names;
mod openright_kernel_contract;
mod package_leads_56;
mod picture_makebox_offset;
mod picture_sizing;
mod preclass_kernel_autoload;
mod process_key_options_sees_load_options;
mod pstricks_drawing;
mod raw_classoptionslist_recorded;
mod raw_provides_version_survives;
mod rawclasses_binding_precedence_and_no_omnibus;
mod shipout_parskip;
mod silence_keeps_diagnostics;
mod stex_raw_ltxml;
mod subdir_dispatch_no_strip;
mod texinputs_usepackage;
mod unicode_caret_notation;

/// Regression: minted's `\newmintinline`/`\newminted`/`\newmint` take an optional
/// `[env-name]` before the two mandatory `{language}{options}` args (real
/// minted.sty: `\newcommand{..}[3][]`). The Rust binding declared them with a
/// two-mandatory `#1#2` signature, so `\newminted[leancode]{lean4}{...}` captured
/// `#1 = "["` and ran `\expandafter\def\csname [\endcsname{...}` — and `\csname
/// [\endcsname` IS the control sequence `\[`, silently redefining display-math open
/// to `\begin{lstlisting}`. Every later `\[` then opened a listing that ran to
/// end-of-file, swallowing the body and `\bibliography` with no `Error:` — a silent
/// bibliography loss. Witness `arXiv:2606.05629` (issue #520). The reporter's first
/// hypothesis (the comment-wrapped `leancode` env runs away) is not the cause: that
/// block sits inside `\begin{comment}` and is discarded; the runaway starts at the
/// first `\[` far earlier.
mod minted_newminted_optional_env_name;

mod alignment_ledger_expansion_pushback;
mod autoload_trigger_identity;
mod expl3_state_and_param_replay;
mod input_routing_and_bbx;
mod kernel_language_and_part_contracts;
mod math_text_font_restore;
/// minted binding quality (follow-up to #520): the inline `\mintinline{lang}{code}`
/// brace form must render without erroring or swallowing following content, and
/// `\begin{minted}{language}` must activate listings' syntax highlighting.
mod minted_inline_and_highlighting;
mod overpic_renders_graphic_and_overlays;
mod perfect_kernel_batch40_43;
pub(crate) mod perfect_kernel_batch46;
mod perfect_kernel_batch47;
mod perfect_kernel_batch48;
mod perfect_kernel_batch49;
mod rtoken_patchcmd;
mod scanner_status;
mod token_kernel_gaps;
mod unicode_format_encoding;
mod unsafe_sites_ratchet;
mod vfs_file_end;
mod xkeyval_internals;

mod accent_composite_expansion;
mod arrowfill_heads;
mod beamer_includegraphics_overlay;
/// Issues #772, #760, #801, #787, #773, #779: the bindings batch of 2026-11-13.
mod bindings_batch1;
mod counter_id_formatters_from_the_dump;
mod datatool_native_load;
mod etex_logo;
mod glossary_refs_post;
mod kernel_fallbacks_never_block_newcommand;
mod latex_via_exemplos_residue;
mod listings_group_closes_its_own_text;
mod listings_virtual_file;
mod mbox_argument_is_bounded;
/// Issue #824: mhchem formulas as chemistry math.
mod mhchem_formula;
mod noexpand_marker_texweb;
mod nomencl_inline;
mod nomencl_nomentbl;
mod perfect_kernel_batch100a;
mod perfect_kernel_batch100b;
mod perfect_kernel_batch100c;
mod perfect_kernel_batch101a;
mod perfect_kernel_batch101b;
mod perfect_kernel_batch101c;
mod perfect_kernel_batch102a;
mod perfect_kernel_batch103a;
mod perfect_kernel_batch103b;
mod perfect_kernel_batch103c;
mod perfect_kernel_batch104a;
mod perfect_kernel_batch104b;
mod perfect_kernel_batch104c;
mod perfect_kernel_batch104d;
mod perfect_kernel_batch105a;
mod perfect_kernel_batch106a;
mod perfect_kernel_batch106b;
mod perfect_kernel_batch106c;
mod perfect_kernel_batch106s;
mod perfect_kernel_batch106t;
mod perfect_kernel_batch107a;
mod perfect_kernel_batch107b;
mod perfect_kernel_batch107c;
mod perfect_kernel_batch107d;
mod perfect_kernel_batch107e;
mod perfect_kernel_batch107f;
mod perfect_kernel_batch107g;
mod perfect_kernel_batch108a;
mod perfect_kernel_batch108b;
mod perfect_kernel_batch131fix;
/// Red/green guards for perfect-kernel batch 50 (PLANS P50 …).
mod perfect_kernel_batch50;
mod perfect_kernel_batch51;
mod perfect_kernel_batch52;
mod perfect_kernel_batch53;
mod perfect_kernel_batch54;
mod perfect_kernel_batch55;
mod perfect_kernel_batch56;
mod perfect_kernel_batch57;
mod perfect_kernel_batch58;
mod perfect_kernel_batch59;
mod perfect_kernel_batch60;
mod perfect_kernel_batch61;
mod perfect_kernel_batch63;
mod perfect_kernel_batch64;
mod perfect_kernel_batch64p;
mod perfect_kernel_batch64qa;
mod perfect_kernel_batch64qb;
mod perfect_kernel_batch64ra;
mod perfect_kernel_batch64s;
mod perfect_kernel_batch64u;
mod perfect_kernel_batch64w;
mod perfect_kernel_batch64x;
mod perfect_kernel_batch64y;
mod perfect_kernel_batch64zb;
mod perfect_kernel_batch64zc;
mod perfect_kernel_batch64zd;
mod perfect_kernel_batch64ze;
mod perfect_kernel_batch64zf;
mod perfect_kernel_batch65;
mod perfect_kernel_batch65a;
mod perfect_kernel_batch65c;
mod perfect_kernel_batch65d;
mod perfect_kernel_batch65e;
mod perfect_kernel_batch65f;
mod perfect_kernel_batch65h;
mod perfect_kernel_batch65i;
mod perfect_kernel_batch65j;
mod perfect_kernel_batch65k;
mod perfect_kernel_batch65l;
mod perfect_kernel_batch65m;
mod perfect_kernel_batch65n;
mod perfect_kernel_batch65o;
mod perfect_kernel_batch65p;
mod perfect_kernel_batch65r;
mod perfect_kernel_batch65s;
mod perfect_kernel_batch65t;
mod perfect_kernel_batch65v;
mod perfect_kernel_batch65w;
mod perfect_kernel_batch65x;
mod perfect_kernel_batch65y;
mod perfect_kernel_batch65z;
mod perfect_kernel_batch66b;
mod perfect_kernel_batch66d;
mod perfect_kernel_batch66e;
mod perfect_kernel_batch66f;
mod perfect_kernel_batch66g;
mod perfect_kernel_batch66h;
mod perfect_kernel_batch66j;
mod perfect_kernel_batch66k;
mod perfect_kernel_batch66l;
mod perfect_kernel_batch66m;
mod perfect_kernel_batch66n;
mod perfect_kernel_batch66o;
mod perfect_kernel_batch66q;
mod perfect_kernel_batch66r;
mod perfect_kernel_batch66t;
mod perfect_kernel_batch66v;
mod perfect_kernel_batch66w;
mod perfect_kernel_batch66x;
mod perfect_kernel_batch66y;
mod perfect_kernel_batch67a;
mod perfect_kernel_batch67b;
mod perfect_kernel_batch67d;
mod perfect_kernel_batch67g;
mod perfect_kernel_batch67j;
mod perfect_kernel_batch67l;
mod perfect_kernel_batch67n;
mod perfect_kernel_batch67p;
mod perfect_kernel_batch67ps;
mod perfect_kernel_batch67q;
mod perfect_kernel_batch67r;
mod perfect_kernel_batch67s;
mod perfect_kernel_batch67u;
mod perfect_kernel_batch67v;
mod perfect_kernel_batch67w;
mod perfect_kernel_batch67x;
mod perfect_kernel_batch67y;
mod perfect_kernel_batch67z;
mod perfect_kernel_batch68b;
mod perfect_kernel_batch68c;
mod perfect_kernel_batch68d;
mod perfect_kernel_batch68f;
mod perfect_kernel_batch68g;
mod perfect_kernel_batch68h;
mod perfect_kernel_batch68i;
mod perfect_kernel_batch68j;
mod perfect_kernel_batch68k;
mod perfect_kernel_batch68n;
mod perfect_kernel_batch68q;
mod perfect_kernel_batch68r;
mod perfect_kernel_batch68s;
mod perfect_kernel_batch68t;
mod perfect_kernel_batch68u;
mod perfect_kernel_batch68v;
mod perfect_kernel_batch68w;
mod perfect_kernel_batch68x;
mod perfect_kernel_batch68y;
mod perfect_kernel_batch68z;
mod perfect_kernel_batch69a;
mod perfect_kernel_batch69b;
mod perfect_kernel_batch69c;
mod perfect_kernel_batch70a;
mod perfect_kernel_batch70b;
mod perfect_kernel_batch70c;
mod perfect_kernel_batch71a;
mod perfect_kernel_batch72a;
mod perfect_kernel_batch72b;
mod perfect_kernel_batch73a;
mod perfect_kernel_batch73b;
mod perfect_kernel_batch74a;
mod perfect_kernel_batch74b;
mod perfect_kernel_batch75a;
mod perfect_kernel_batch76a;
mod perfect_kernel_batch77c;
mod perfect_kernel_batch77d;
mod perfect_kernel_batch77f;
mod perfect_kernel_batch77g;
mod perfect_kernel_batch77h;
mod perfect_kernel_batch77i;
mod perfect_kernel_batch77j;
mod perfect_kernel_batch77k;
mod perfect_kernel_batch77m;
mod perfect_kernel_batch77n;
mod perfect_kernel_batch77o;
mod perfect_kernel_batch77p;
mod perfect_kernel_batch77q;
mod perfect_kernel_batch77r;
mod perfect_kernel_batch77s;
mod perfect_kernel_batch77t;
mod perfect_kernel_batch77u;
mod perfect_kernel_batch77v;
mod perfect_kernel_batch77w;
mod perfect_kernel_batch77x;
mod perfect_kernel_batch77y;
mod perfect_kernel_batch78a;
mod perfect_kernel_batch78b;
mod perfect_kernel_batch78c;
mod perfect_kernel_batch78d;
mod perfect_kernel_batch78e;
mod perfect_kernel_batch78f;
mod perfect_kernel_batch78g;
mod perfect_kernel_batch78h;
mod perfect_kernel_batch78i;
mod perfect_kernel_batch78j;
mod perfect_kernel_batch78k;
mod perfect_kernel_batch78l;
mod perfect_kernel_batch78m;
mod perfect_kernel_batch78n;
mod perfect_kernel_batch78o;
mod perfect_kernel_batch78p;
mod perfect_kernel_batch78q;
mod perfect_kernel_batch78r;
mod perfect_kernel_batch78s;
mod perfect_kernel_batch78t;
mod perfect_kernel_batch78u;
mod perfect_kernel_batch78v;
mod perfect_kernel_batch78w;
mod perfect_kernel_batch78x;
mod perfect_kernel_batch78y;
mod perfect_kernel_batch78z;
mod perfect_kernel_batch79a;
mod perfect_kernel_batch79b;
mod perfect_kernel_batch79c;
mod perfect_kernel_batch79d;
mod perfect_kernel_batch79e;
mod perfect_kernel_batch79f;
mod perfect_kernel_batch79g;
mod perfect_kernel_batch79h;
mod perfect_kernel_batch79i;
mod perfect_kernel_batch79j;
mod perfect_kernel_batch79k;
mod perfect_kernel_batch79l;
mod perfect_kernel_batch79m;
mod perfect_kernel_batch79n;
mod perfect_kernel_batch79o;
mod perfect_kernel_batch79p;
mod perfect_kernel_batch79q;
mod perfect_kernel_batch79r;
mod perfect_kernel_batch79s;
mod perfect_kernel_batch79t;
mod perfect_kernel_batch79u;
mod perfect_kernel_batch79v;
mod perfect_kernel_batch79w;
mod perfect_kernel_batch79x;
mod perfect_kernel_batch79z;
mod perfect_kernel_batch80a;
mod perfect_kernel_batch81;
mod perfect_kernel_batch84a;
mod perfect_kernel_batch84b;
mod perfect_kernel_batch84c;
mod perfect_kernel_batch85a;
mod perfect_kernel_batch85b;
mod perfect_kernel_batch86a;
mod perfect_kernel_batch86c;
mod perfect_kernel_batch86d;
mod perfect_kernel_batch86g;
mod perfect_kernel_batch86i;
mod perfect_kernel_batch87a;
mod perfect_kernel_batch88b;
mod perfect_kernel_batch89a;
mod perfect_kernel_batch89b;
mod perfect_kernel_batch89c;
mod perfect_kernel_batch89d;
mod perfect_kernel_batch90a;
mod perfect_kernel_batch91a;
mod perfect_kernel_batch92a;
mod perfect_kernel_batch92b;
mod perfect_kernel_batch92c;
mod perfect_kernel_batch92e;
mod perfect_kernel_batch92f;
mod perfect_kernel_batch92g;
mod perfect_kernel_batch93a;
mod perfect_kernel_batch94a;
mod perfect_kernel_batch94b;
mod perfect_kernel_batch95b;
mod perfect_kernel_batch95c;
mod perfect_kernel_batch95d;
mod perfect_kernel_batch95e;
mod perfect_kernel_batch97b;
mod perfect_kernel_batch97c;
mod perfect_kernel_batch97d;
mod perfect_kernel_batch97e;
mod perfect_kernel_batch97f;
mod perfect_kernel_batch98a;
mod perfect_kernel_batch98b;
mod perfect_kernel_batch98c;
mod perfect_kernel_batch98d;
mod perfect_kernel_batch98e;
mod perfect_kernel_batch99b;
/// A11YNOTES: a note's mark takes the focus and is described by its content, on every split page (OD #1327).
mod perfect_kernel_batcha11ynotes;
/// AAAILABEL: aaai's `\affiliations` store, a macro delimited by `_`, on the displaced-setter route; OD #767 (formerly
/// #955). FMNAMELESS: a line no name claims is the document's note (OD #1063).
mod perfect_kernel_batchaaailabel;
/// AALONGEXT: a shipped file that loads the file it declares is that file's extension, read raw as itself (OD #731
/// rules 0 and 12): A&A's aalongtable.sty.
mod perfect_kernel_batchaalongext;
/// AASREPLACED: AASTeX 6.x's `\added`/`\deleted`/`\replaced`/`\explain` read with the class's arity and optional
/// `[id]`: the added and the new text, nothing for the rest, unless the class option `trackchanges`.
mod perfect_kernel_batchaasreplaced;
mod perfect_kernel_batchabsfix;
mod perfect_kernel_batchabsname;
/// ACKBLOCK: an acknowledgements environment keeps its blocks; its end passes, reported, when a unit closed it.
mod perfect_kernel_batchackblock;
/// ACKREDEF: an acknowledgements end whose begin a class redefined (opening nothing) passes, as revtex's `\par` end.
mod perfect_kernel_batchackredef;
mod perfect_kernel_batchacksword;
/// ACLAP: one binding for the 1994-2000 ACL and COLING styles (aclap, colacl, eaclap, colap) and fullname.sty.
mod perfect_kernel_batchaclap;
mod perfect_kernel_batchacmteaser;
mod perfect_kernel_batchagukeypoints;
mod perfect_kernel_batchalgboxlist;
mod perfect_kernel_batchalgo397;
/// ALGTAGGAP: a numbered algorithm line's number is separated from its code in the HTML.
mod perfect_kernel_batchalgtaggap;
/// ALGXRETURNEND: in algorithmicx's noEnd style the text after a hidden `\End…` starts its own line.
mod perfect_kernel_batchalgxreturnend;
/// AMSLABELS: amsmath's "Multiple \label's" errs only where TeX does (row-head order, autonum, empheq displays).
mod perfect_kernel_batchamslabels;
/// AMSNONUMLABEL: a `\label` on an amsmath align-family untagged row names the next tagged row (`\df@label`).
mod perfect_kernel_batchamsnonumlabel;
mod perfect_kernel_batchamsppt;
mod perfect_kernel_batchamspptmat;
/// AMSSPLITRELET: gather and the align family `\let\split\insplit@` (amsmath.sty:1565, :1749), whatever a document made
/// of `\split`.
mod perfect_kernel_batchamssplitrelet;
mod perfect_kernel_batchamstexw;
/// AMSTHMCOPYQED: a refused class copy of amsthm's `{proof}` runs its begin and end code for their effects
/// around the binding's proof (asl.cls's `\oldqedsymbol` save and restore).
mod perfect_kernel_batchamsthmcopyqed;
/// AMSTHMEMBED: `\[` carries the `$$` latex.ltx keeps for amsthm's patch, which class copies inlining amsthm 2.20
/// read; OD #1276.
mod perfect_kernel_batchamsthmembed;
/// AMSTHMMARKS: a class the amsthm binding's signature routed defines its own proof end marks while it is read.
mod perfect_kernel_batchamsthmmarks;
/// AMSTHMMARKUP: a raw class that inlines amsthm loads the amsthm binding first, whose locks refuse the copy's
/// `\newtheorem` and `{proof}`.
mod perfect_kernel_batchamsthmmarkup;
/// ARYDSHLN: arydshln's dashed rules are each border side's, drawn dashed in the HTML (upstream PR 2889); OD #1025.
mod perfect_kernel_batcharydshln;
mod perfect_kernel_batchaut1;
/// AUTHGDEF: a raw `\@author` the title page prints, with no `\author` call, is the document's authors; side-by-side
/// tabulars in it are LaTeX's `\and`.
mod perfect_kernel_batchauthgdef;
/// AUTHORBOXES: boxes side by side in an author block are the columns `\and` makes.
mod perfect_kernel_batchauthorboxes;
/// AUTHORLOCK: the document's own `\align`, and `\begin{align}` ours, where pdflatex fails.
mod perfect_kernel_batchauthorlock;
/// AUTOREFSELF: an autoref name whose definition names itself is not run at its targets; a reference printing it errs
/// once.
mod perfect_kernel_batchautorefself;
mod perfect_kernel_batchbackmatter;
mod perfect_kernel_batchbbwindow;
mod perfect_kernel_batchbc1;
/// BEAMERMODE: beamer's `\mode<spec>` for another mode skips whole lines up to a stop mark (beamer-theme-albi 2.0);
/// the class options `handout` and `trans` set the mode every `<…>` is read for, by beamerbasedecode.sty's rules.
mod perfect_kernel_batchbeamermode;
/// BIBLATEXCITET: a textual biblatex citation of a labelled entry (alphabetic, a shorthand) prints its label, not
/// "Name []"; OD #786.
mod perfect_kernel_batchbiblatexcitet;
/// BINDGAPS3: names a raw-read file takes from a binding — the paper options' registers, hyperref's `\HyOrg@appendix`/
/// `\HyOrg@url`, graphicx's `\Grot@box@std`/`\Grot@box@kv`.
mod perfect_kernel_batchbindgaps3;
/// BLKFENCE: blkarray's block delimiters as fence columns; a fence alone in a cell leaves its formula parsed; OD #1218.
mod perfect_kernel_batchblkarray3;
mod perfect_kernel_batchblkfence;
/// BLKFENCEUNK: the cell and paragraph edge trims stop at a formula; a fence's strut no longer prints "UNKNOWN".
mod perfect_kernel_batchblkfenceunk;
/// BLOCKPLACE: a note its binding declares printed under the names sits there, before the abstract; OD #1074.
mod perfect_kernel_batchblockplace;
/// BLXCITEFORMS: biblatex's multicite commands keep their notes (the list's too); `\citeyear` prints the year in
/// every style.
mod perfect_kernel_batchblxciteforms;
mod perfect_kernel_batchbmcart;
/// BOXEDEPS: boxedeps.tex's user layer over `\includegraphics`; a shipped copy is read after the binding.
mod perfect_kernel_batchboxedeps;
mod perfect_kernel_batchboxedimg;
/// BXJSOCTETS: the bxjs classes read with `\!` a one-character `\noexpand` (pdfTeX reads three octets; OD 1497).
mod perfect_kernel_batchbxjsoctets;
mod perfect_kernel_batchc1;
/// C1BYTEACTIVE: a C1 byte under `[utf8]` that the document took over (`\catcode`, its own meaning) stays active,
/// so its `\def` names and prints it (2205.07691; OD #481, OD #1230).
mod perfect_kernel_batchc1byteactive;
/// CAPINBLOCK: a `\noindent` paragraph beside a caption in a minipage boxed in running text is placed as without it;
/// KNOWN_PERL_ERRORS #553.
mod perfect_kernel_batchcapinblock;
/// CAPSEPMATH: a caption separator holding math is typeset in the tag; an empty label leaves no tag (OD #1303).
mod perfect_kernel_batchcapsepmath;
mod perfect_kernel_batchcau1;
/// CHARNONBMP: a character code above 255 keeps its character, with a Warning under the pdfTeX persona (D-42).
mod perfect_kernel_batchcharnonbmp;
/// CJKBOX: CJK.sty's `{CJK}`/`{CJK*}` make no box; the body sits in the line or the paragraphs it is used in
/// (KNOWN_PERL_ERRORS 1489).
mod perfect_kernel_batchcjkbox;
mod perfect_kernel_batchck2b;
mod perfect_kernel_batchcl1;
mod perfect_kernel_batchcl2;
mod perfect_kernel_batchcl3;
mod perfect_kernel_batchcl4;
mod perfect_kernel_batchcl6;
mod perfect_kernel_batchcl7;
mod perfect_kernel_batchcl8;
mod perfect_kernel_batchcl9;
/// CLASSCITESTYLE: a class binding that loads natbib applies the class's own citation style (AAS unsorted, jfm, mn2e).
mod perfect_kernel_batchclasscitestyle;
/// Batch CLASSCOPY: a class of its own name that its header says is a bound one is read as that class (OD #1560).
mod perfect_kernel_batchclasscopy;
/// CLIHARD: the front end's early warnings reach the log; `-q` hides Info and Warnings, never Errors (OD #1158).
mod perfect_kernel_batchclihard;
/// CLISMALL: latexml.sty's `tokenlimit` holds past a file open, as `--token-limit` does.
mod perfect_kernel_batchclismall;
/// CLIWIRE: the CLI options as latexmlc applies them; OD #1158.
mod perfect_kernel_batchcliwire;
/// CLUSTFIX: run-397 binding gaps — pasj00 without its class, the 1998 aipproc, `\cite*` under the lock, elsart's switches.
mod perfect_kernel_batchclustfix;
/// CLUSTFIX2: run-397 binding gaps — ar5iv's `\href` anchor layer, pasj00's `\timeform` without its class, psfig's
/// `\psfigurepath`, `\sep` in revtex4's `\keywords`.
mod perfect_kernel_batchclustfix2;
/// CLUSTFIX3: run-397 Error roots — amsmath's `\[`/`\]`, `\robustify` of a native, pgfkeys natives over a pgf 2.00
/// file, doublespace's `\setstretch`.
mod perfect_kernel_batchclustfix3;
/// CMPJ1: cmpj's `\refaddr` marks resolve as TeX's second run (`cmpj_sty.rs`).
mod perfect_kernel_batchcmpj1;
/// COLKNOWN: the pages whose print column (`panelcolumn`) stays unstated.
mod perfect_kernel_batchcolknown;
mod perfect_kernel_batchcolorbracket;
mod perfect_kernel_batchconfine2;
/// COPYROUTE: a paper's copy of a bound file read where the binding reads it, its own request for the file the real one;
/// `\Provides…` records the requested name.
mod perfect_kernel_batchcopyroute;
/// COUNTERCHAIN: a theorem sharing a counter that shares one steps the end of the chain; thmtools' sibling aliases
/// the counter and names the theorem for `\autoref`.
mod perfect_kernel_batchcounterchain;
mod perfect_kernel_batchcr10a;
mod perfect_kernel_batchcr10b;
mod perfect_kernel_batchcr10c;
mod perfect_kernel_batchcr2;
mod perfect_kernel_batchcr3;
mod perfect_kernel_batchcr4;
mod perfect_kernel_batchcr4b;
mod perfect_kernel_batchcr6;
mod perfect_kernel_batchcr7;
mod perfect_kernel_batchcr8;
/// CRASH397B: run-397 crash/Fatal roots — a cycle of counter reset lists, an active `@` in the bibliography mouth,
/// an alpha label's non-ASCII year, a defining command's `{\cs}` argument read as tokens.
mod perfect_kernel_batchcrash397b;
/// CREFPREFIX: cleveref's `\cref@constructprefix`, native for its release, gives what the raw macros give (OD #1243).
mod perfect_kernel_batchcrefprefix;
/// `cycle_guard.rs` `MAX_WINDOW` 10 → 32: loops of period 11 to 32 end as the cycle Fatal.
mod perfect_kernel_batchcyclepersist;
mod perfect_kernel_batchcyclewin;
/// D4FRACREL: every sized thing of an exact float states its fraction of its line box; else none, counted (batch 3a
/// FRACTION-REL); OD #1190.
mod perfect_kernel_batchd4fracrel;
/// D4LINE: a sized float states its line only where it is wholly relative to it (batch 2a LINE-REL); OD #1190.
mod perfect_kernel_batchd4line;
/// D4LINEPAGE2: on TeX's page a starred float states its line, an absolute width its fraction and the float its column
/// in em; every page that is not TeX's states nothing, counted (batch 2b LINE-PAGE).
mod perfect_kernel_batchd4linepage2;
/// D4UNITS: a raster graphic's box is its pixels at their own density, else 72 dpi (OD #1188).
mod perfect_kernel_batchd4units;
/// INVDAG: the frontmatter invents no glyph — an unmarked note outside the creators shows its content with none, an authblk
/// label no `\affil` explains shows on its name (OD #1063, #1064).
mod perfect_kernel_batchdateicml;
mod perfect_kernel_batchdateleg;
mod perfect_kernel_batchdel3;
/// After any Fatal, later Errors are ignored as Perl ignores them.
mod perfect_kernel_batchdigfatalmute;
/// DISPLAYNOTES: a footnote beside the rows of a display reaches the page, once, in the row it belongs to.
mod perfect_kernel_batchdisplaynotes;
mod perfect_kernel_batchdrawtext;
mod perfect_kernel_batchdtl1;
mod perfect_kernel_batche0;
mod perfect_kernel_batche1x;
/// EBAMSNAME: amsart's `\shorttitle` is the stored text; a heading reads no name from a class's field setter.
mod perfect_kernel_batchebamsname;
/// EBTITLESEC: titlesec's `\ttlf@<sec>` format record, kept as titlesec.sty keeps it and read back as data (KPE 1495).
mod perfect_kernel_batchebtitlesec;
/// EBVERBCAP: a `.bbl` verbatim field reads the rest of its `\verb` line raw; a caption's list copy, which TeX only
/// writes, reads the `\lx@empty` stand-in.
mod perfect_kernel_batchebverbcap;
mod perfect_kernel_batchebvspace;
mod perfect_kernel_batchecrcstub;
mod perfect_kernel_batchedgespace;
/// QBEZIERSEP: `\qbezier`/`\bezier`/`\cbezier` discard what stands between their pairs, as latex.ltx's delimited
/// parameters do (`SkipToPair`), unless no whole pair follows.
mod perfect_kernel_batcheepictpic;
/// EJ1: a frontmatter setter inside an emitted item of an author block writes its entry once — ejpecp's `\EMAIL` in a
/// `\footnote` or `\thanks` of `\AUTHORS` (1406.5876, 1904.02213, 1904.07135, 2206.01959; OD #993).
mod perfect_kernel_batchej1;
/// EMPHEQLEFTTAB r1: an Error inside empheq's `left`/`right` box is located in the document (Gullet.pm:150-162).
mod perfect_kernel_batchempheqlefttab;
/// ENCURL: babel's safe actives in the URL readers, utf8.def's control-character error, inputenc's ranges, xargs's
/// space-restoring peek.
mod perfect_kernel_batchencurl;
/// ENUMNEXTLINE: enumitem's description `style=nextline`/`multiline` is a class on the list the bundled CSS lays out
/// (issue 1210, OD #1264).
mod perfect_kernel_batchenumnextline;
/// ENVTRK1: a url.sty command's non-brace delimiter ends the url as read (a letter one at the next letter), and one
/// never closed errs and reads nothing (2409.10828, 2103.11008, 1503.07894; OD #1287).
mod perfect_kernel_batchenvtrk1;
/// ENVTRK2: three bindings that left an environment open — MnSymbol's undefined names, amsart compat's `pf`, minted's
/// `\newminted` (2311.17712, math9807091, math9512221, 2104.01661).
mod perfect_kernel_batchenvtrk2;
/// EOFBIND: four bindings whose delimited reading ran past the end of the file read as their packages do —
/// algpseudocodex, amsppt's `\subheading`, longtable's `\longtable`/`\LT@output`, jmlr's `\addr`.
mod perfect_kernel_batcheofbind;
/// EOFRUNAWAY: at the true end of input a macro re-requesting an argument it missed there is abandoned, TeX's "File
/// ended while scanning use of", where Perl's put-back reruns it to the error cap (2511.11682, 2510.17429).
mod perfect_kernel_batcheofrunaway;
/// EPSBOX: epsbox.sty's user layer over `\includegraphics`; a shipped copy is read after the binding.
mod perfect_kernel_batchepsbox;
/// EPSFSIZEHOOK: `\epsfbox` (epsf, epsfig) calls the document's `\epsfsize` hook (KNOWN_PERL_ERRORS #1117).
mod perfect_kernel_batchepsfsizehook;
/// EQALIGNNO: equations.sty's `{eqalignno}`/`{eqalignno*}` are the kernel eqnarray over its two columns, numbered row by
/// row (KNOWN_PERL_ERRORS #1423).
mod perfect_kernel_batcheqalignno;
/// EQUALHATAMS: amsmath's accents are robust, so a bare `\hat` survives ifthen's `\equal` and `\protected@edef`
/// (2509.20986); accents.sty's `\underaccent` reads one through its `\protect \hat␣` (OD #1310).
mod perfect_kernel_batchequalhatams;
mod perfect_kernel_batcherr2;
mod perfect_kernel_batchf1;
/// FA5ALTONLY: an alt-only FontAwesome name's `icon-not-found` Error names the icon as written (OD #1244).
mod perfect_kernel_batchfa5altonly;
/// FAICONS: a FontAwesome icon's unmapped-glyph Warning (ar5iv issue 512).
mod perfect_kernel_batchfaicons;
/// FATALBACKSTOP: a resource Fatal a binding catches still stops the reading (DG 2026-12-18; OD #251, #1028).
mod perfect_kernel_batchfatalbackstop;
/// FATALSOFT: parameters numbered as tex.web §476 numbers them, an Error each (KNOWN_PERL_ERRORS #1462); the kernel's
/// `\in@`; xargs's count read as a TeX number.
mod perfect_kernel_batchfatalsoft;
mod perfect_kernel_batchfb2a;
mod perfect_kernel_batchfb2b2;
mod perfect_kernel_batchfb2b3;
/// FINDFILEUTF8: a non-ASCII file name matched against the binding registry by bytes.
mod perfect_kernel_batchfindfileutf8;
// Guards for batch FIGSWITCH: the class of a drawing, the width of a lone small image (FIGURE_MODEL.md §7 row 5).
mod perfect_kernel_batchfigswitch;
mod perfect_kernel_batchfix991;
/// FIX995: an image copy honours `--sitedirectory`; generated image names are shared by every page of a run (issue 995).
mod perfect_kernel_batchfix995;
/// FLOATINNOTE: a wrap float in a container that cannot hold it (abstract, note, quote) floats out after it (OD #1254).
mod perfect_kernel_batchfloatinnote;
/// FLOATWALK: a float reads each of its paragraphs once a walk, however many images stand in it.
mod perfect_kernel_batchfloatwalk;
/// FLTW: a float's width registers as its package sets them (wrapfig, rotating, floatflt, `\@xfloat`).
mod perfect_kernel_batchfltw;
/// FMRG: the red/green suite of frontmatter mark association — every witness and reviewer probe of the shared-note
/// campaign against its pdflatex oracle (DG 2026-11-16).
mod perfect_kernel_batchfmmarks;
mod perfect_kernel_batchfmp2;
mod perfect_kernel_batchfms1;
mod perfect_kernel_batchfms2a1;
mod perfect_kernel_batchfms2a2;
mod perfect_kernel_batchfms2a2r4;
mod perfect_kernel_batchfms2a2r5;
mod perfect_kernel_batchfms2a2r6;
mod perfect_kernel_batchfms2a2r7;
mod perfect_kernel_batchfms2a2r8;
mod perfect_kernel_batchfms2b;
mod perfect_kernel_batchfmwitness;
mod perfect_kernel_batchfn1;
/// FONTMAPS: kpfonts/pxfonts/txfonts symbolsC, mathdesign MDA/MDB and msam's "39 decode through maps from the fonts.
mod perfect_kernel_batchfontmaps;
mod perfect_kernel_batchfontmaps2;
mod perfect_kernel_batchfontscale;
mod perfect_kernel_batchfracfold;
mod perfect_kernel_batchfs1;
/// FUPB: #944's follow-ups — a declared math alphabet's name is a token; the TeX-level `\DeclareOption{}` keeps `\ds@`.
mod perfect_kernel_batchfullpagewidth;
mod perfect_kernel_batchfupb;
mod perfect_kernel_batchfx24;
mod perfect_kernel_batchfx25;
mod perfect_kernel_batchfx3;
mod perfect_kernel_batchfx4;
mod perfect_kernel_batchfx5;
/// GL1: an e-mail label glued to its address names the line's contact, the address its content; OD #956.
mod perfect_kernel_batchga1;
mod perfect_kernel_batchga2;
mod perfect_kernel_batchga5;
mod perfect_kernel_batchgeomraw;
/// GEOMZAP: option lists stored and compared space-zapped, as latex.ltx stores them (a repeat load, a pass, class options).
mod perfect_kernel_batchgeomzap;
mod perfect_kernel_batchgl1;
/// GLSPOSTDOT: a glossary's descriptions end with its `\glspostdescription` (the period); OD #1180.
mod perfect_kernel_batchglspostdot;
/// INLINETIKZBASE: a picture inside a larger formula is its wrapped svg; nested math keeps its `ltx:Math`.
mod perfect_kernel_batchgnflink;
mod perfect_kernel_batchgroupdepthlimit;
/// GUESSOPTOUT: latexml.sty's tabular-header guess options take effect on a repeat load (issue 1393); OD 1334.
mod perfect_kernel_batchguessoptout;
/// HALIGNINT: a picture's text sets `\halign` as TeX does; `align=` lines and pgf matrices stay SVG; OD #1167.
mod perfect_kernel_batchhalignint;
/// HG1: the guards DEL1 left hollow asserting again — rows of one table, the wrong ones `_red.tex` catalog repros.
mod perfect_kernel_batchharden397;
/// HEPUNITS: a paper written for hepunits 1.x keeps its units under TL's 2.0.0; `\xspace` at a box's end; OD #1307.
mod perfect_kernel_batchhepunits;
mod perfect_kernel_batchhg1;
/// HOISTRE: a package loaded inside a group keeps the meanings it re-binds there (natbib's `\bibitem`; OD #282).
mod perfect_kernel_batchhoistre;
/// HYPERPROV: the ar5iv preload provides `\texorpdfstring` and atbegshi's shipout hooks (OD #588).
mod perfect_kernel_batchhyperprov;
mod perfect_kernel_batchi736;
mod perfect_kernel_batchi802;
mod perfect_kernel_batchicmlsym;
/// IEEEAPPX: a `{` after IEEEtran's argument-less `\appendix` opens a plain group, not an argument; OD #793.
mod perfect_kernel_batchieeeappx;
/// IEEEROUTE: IEEEtran's block notes routed by kind (`\thanks` "<names> is/are with …"); OD #1072.
mod perfect_kernel_batchieeeroute;
/// IFACCONF: ifacconf.cls's author block is the frontmatter, each address its labelled authors'.
mod perfect_kernel_batchifacconf;
/// IFCSNAMEEND: a `\noexpand`ed control sequence ends a `\csname` name as "Missing \endcsname"; OD #1260.
mod perfect_kernel_batchifcsnameend;
/// IFSTUBRUNOFF: an undefined `\ifX` its input never closes is an undefined control sequence, not a skip; OD #1269.
mod perfect_kernel_batchifstubrunoff;
/// IJCAICITENAME: the ijcai binding borrows natbib; a paper's copy keeps the names the binding claims.
mod perfect_kernel_batchijcaicitename;
mod perfect_kernel_batchimg1;
/// IMGONEDPI: a raster's stated resolution too small for its pixel count is ignored with pdfTeX's Warning; OD #1188.
mod perfect_kernel_batchimgonedpi;
/// INLINECTOR: a constructor setting authored text where TeX starts the paragraph enters horizontal mode, so the space
/// after it is kept (aa `\object`, llncs `\url`, amsppt `\cite`, `\lx@orcidlink`, a Rhai binding); OD #1079.
mod perfect_kernel_batchinlinector;
mod perfect_kernel_batchinlinetikzbase;
mod perfect_kernel_batchinputhline;
mod perfect_kernel_batchint19;
mod perfect_kernel_batchint20;
mod perfect_kernel_batchint23;
/// INTERTEXT: the page of an `\intertext` that holds more than words (issue 1670).
mod perfect_kernel_batchintertext;
/// INTERTEXTNUM: a display inside an equation group numbers in its own group and leaves `\@eqnsw` to the next row.
mod perfect_kernel_batchintertextnum;
mod perfect_kernel_batchinvdag;
mod perfect_kernel_batchio1;
mod perfect_kernel_batchio3b;
mod perfect_kernel_batchissue1131;
mod perfect_kernel_batchissue1132;
/// ISSUE1133: listings' delimiters read as listings reads them: `[m]` strings, unclosed strings, the language keys.
mod perfect_kernel_batchissue1133;
mod perfect_kernel_batchissue1136;
mod perfect_kernel_batchissue1146;
/// ISSUE1208: a glossaries reference links to its entry in the printed list.
mod perfect_kernel_batchissue1208;
/// ISSUE1251: a standalone sub-file's preamble is skipped on every route, as standalone.sty does.
mod perfect_kernel_batchissue1251;
/// ISSUE1253: a reference to a target whose own tag has no letter or digit prints that tag alone (`\tag{+}`: "+").
mod perfect_kernel_batchissue1253;
/// ISSUE1277: `\pdftexrevision` is the tree's pdfTeX; latex.ltx reads a glyphtounicode.tex that inputs another.
mod perfect_kernel_batchissue1277;
/// ISSUE1328: apxproof's `\section` wrapper titles each appendix group "Proofs for Section N (title)".
mod perfect_kernel_batchissue1328;
/// JOVCITEBCA: a refused `\cite`'s label macro whose head has no meaning is not run; a citation's label macros print
/// its entry's reference forms.
mod perfect_kernel_batchjovcitebca;
/// JOVDOC: `\begin{document}`'s walk lets `\document` to `\@notprerr` (latex.ltx:9537), so
/// `\ifx\@onlypreamble\document` reads "in the body".
mod perfect_kernel_batchjovdoc;
mod perfect_kernel_batchkapproc;
mod perfect_kernel_batchkb1;
mod perfect_kernel_batchkb2;
mod perfect_kernel_batchkey1;
/// KLUDGE1101: a failed alignment cell or wrapped formula gets Perl's fallback layout (`parse_kludge`; issue 1101).
mod perfect_kernel_batchkludge1101;
/// KNOWNCAUSEA: a class binding loads the table packages its class loads (`\extrarowheight`, `\newcolumntype`).
mod perfect_kernel_batchknowncausea;
/// LABELWHERE: a reference to an unnumbered theorem prints its section's number (OD #813).
mod perfect_kernel_batchlabelwhere;
/// LASTBOX: a box 0pt wide never breaks its line in the HTML page (easybmat's dotted lines).
mod perfect_kernel_batchlastboxr;
/// LEQNOCELL: an untagged row of a leqno equation table keeps an empty left tag cell (ar5iv issue 227).
mod perfect_kernel_batchleqnocell;
/// LIPICS18AUTHOR: a lipics class copy that defines the five-part `\author` (lipics-v2018 and its renamed copies) has
/// the binding's five-part `\author`; v2018's funding is the name's numbered footnote.
mod perfect_kernel_batchlipics18author;
/// LIPICSCCS: the LIPIcs/OASIcs title-block metadata as the class prints it — `\ccsdesc` levels joined by "→" under
/// the class's heading, the related version, category and supplement labelled pubnotes; OD #1315.
mod perfect_kernel_batchlipicsccs;
/// LIPICSMETAMARKS: the LIPIcs/OASIcs event, series and copyright setters as the one block the class's
/// `\copyrightline` prints (a `copyright` pubnote) and the event DOI; the running heads dropped.
mod perfect_kernel_batchlipicsmetamarks;
/// LISTINLINE: an inline listing runs the `\lst@Init`/`\lst@DeInit` bracket (2411.07667); realboxes' colour internals.
mod perfect_kernel_batchlistinline;
/// LISTSHORT: latex.ltx's `\list`, `\usecounter` and `\@mklab` are not `\long`: a `\par` argument ends the call
/// (1310.5566).
mod perfect_kernel_batchlistshort;
/// LLNCSMARKS: llncs's own `\@fnsymbol` (⋆ ⋆⋆ …), its title block's marks and the body's `\fnsymbol`; OD #1060.
mod perfect_kernel_batchllncs;
mod perfect_kernel_batchlo1;
mod perfect_kernel_batchlo2;
mod perfect_kernel_batchlo3;
mod perfect_kernel_batchlo4;
mod perfect_kernel_batchloadfix4;
/// LOGO1: what a constructor prints of its own (`\LaTeX`, `\TeX`) is ink of the name or line it is in (amsldoc).
mod perfect_kernel_batchlogo1;
/// LOOPFIX: run-397 alias-cycle loop Fatals — apacite, amsmath's `\X@` lets, revtex's hyperref preload, physics,
/// slashed (OD #1100).
mod perfect_kernel_batchloop423c1;
mod perfect_kernel_batchloopfix;
/// LOOPFN: the pushback limit's Fatal names its source line.
mod perfect_kernel_batchloopfn;
/// LOOPFUSE: which Fatal, and which command's Error, a token list that expands without end stops with; OD #1517.
mod perfect_kernel_batchloopfuse;
/// LOSTF (OD ruling 13): three frontmatter content regressions — fcs's corresponding mark, vmsta's name parts, the pazh/astl
/// title code's marks; OD #905, #802, #941.
mod perfect_kernel_batchlostf;
/// LRDISPLAY: `\[` and `$$` in restricted horizontal mode are an empty formula, as tex.web §1138; OD #1284.
mod perfect_kernel_batchlrdisplay;
/// LSTESCAPE: a listings escape is read under the catcodes listings has around the listing; OD #1320.
mod perfect_kernel_batchlstescape;
/// LSTESCAPELEAK: a listings escape that leaves a group open changes no line end after the listing; OD #1320.
mod perfect_kernel_batchlstescapeleak;
/// LSTKVEOF: a key list cut off by the end of a file ends as the user's call's runaway, `\lstinline` named.
mod perfect_kernel_batchlstkveof;
/// LTCHECKFREE: a paper's own longtable keeps its own `{longtable}`, with its column check or without it (OD #731
/// rule 15).
mod perfect_kernel_batchltcheckfree;
/// LTERRAA: A&A's long tables are set in one column and the class is two-column; AASTeX 5.x's `preprint2` is
/// two-column with a one-column appendix (OD #1197).
mod perfect_kernel_batchlterraa;
/// LTERRPRE: IEEEtran's `\if@twocolumn` follows its column options; REVTeX 4.x's own `\longtable` (no one-column check)
/// is in force from `\begin{document}` — the prerequisites of row R LTERRSEV.
mod perfect_kernel_batchlterrpre;
/// LTERRSEV: multicol's `\col@number` is the environment's column count, read by longtable's one-column check, whose
/// `\LT@err` is an Error, as longtable.sty's (an Info until LTCHECKFREE; OD #1197).
mod perfect_kernel_batchlterrsev;
/// LTXOWN: a paper's copy of a format-owned module (babel, expl3, xparse, l3keys2e) yields to the tree's file (OD #1142).
mod perfect_kernel_batchltxown;
/// LUAFONT: document Lua's `font`, `lang` and `vf` never crash the texlua child; `font` mirrors the current font (OD #1081).
mod perfect_kernel_batchluafont;
mod perfect_kernel_batchm1;
mod perfect_kernel_batchm3;
/// MACSYNC: the binding macros mean what Perl's same-named API means (AUDMAC).
mod perfect_kernel_batchmacsync;
/// MAINPICK: an archive's main file is its document — not a preamble with its own `\documentclass`, and a LaTeX
/// document of any name (flatex's `main.flt`) when no file has a TeX extension; OD #1306.
mod perfect_kernel_batchmainpick;
/// MAINPICKFOLLOW: the main-file follower reads each file once and at most 256 per candidate, and says so where the
/// cap stops it.
mod perfect_kernel_batchmainpickfollow;
/// MANFM: two manual-sweep frontmatter regressions — an ams-based class's own `\@setauthors` run (ijmart), the default
/// e-mail label digested with no e-mail (lineno).
mod perfect_kernel_batchmanfm;
/// MARKBIND: class bindings compute their title marks and footnote steps (mnras, lni, REVTeX's aip/sor), the internal
/// Frontmatter keys declared.
mod perfect_kernel_batchmarkbind;
/// MARKKEY1: frontmatter marks keyed by the footnote number, one note across its copies (`idref`), the page's mark rules;
/// OD #1058, #1059.
mod perfect_kernel_batchmarkkey1;
mod perfect_kernel_batchmarkscale;
/// MATHANCHOR: a `\hypertarget` in a formula keeps its name, and links reach it.
mod perfect_kernel_batchmathanchor;
/// MATHKLUDGEHINT: a space of 10pt or more stays in a formula that does not parse, as Perl's kludge keeps it.
mod perfect_kernel_batchmathkludgehint;
/// MATHSAMPLE: the deeper readings of a formula's bars judge the trees already sampled.
mod perfect_kernel_batchmathsample;
mod perfect_kernel_batchmathsize;
/// HINTSPACE: an author's space in a formula stays beside items that are no operators, and after a script.
mod perfect_kernel_batchmathspace;
/// MB1: the one label rule of the Kind step's lines — a labelled line named after the class's name of the entry, a
/// mailbox link line's as an e-mail label's; OD #992.
mod perfect_kernel_batchmb1;
/// MB2: the entry-name join — aa's name as aa.cls prints it ("Correspondence to: ", one space before a label), a
/// glued-label line named by the class; OD #944, #992.
mod perfect_kernel_batchmb2;
/// MEANINGPROTECT: `\meaning` of a kernel binding standing in for a robust command prints TeX's wrapper text (OD #1221).
mod perfect_kernel_batchmeaningprotect;
/// MEM1: memoir's (and oblivoir's) `\newlistof` lists are the kernel's list element.
mod perfect_kernel_batchmem1;
/// MINTEDCACHEV2: minted's cached Pygments colours are read from any cache layout a paper ships.
mod perfect_kernel_batchmintedcachev2;
/// MINTEDDISPATCH: minted's version-dependent commands are per-version internals behind one dispatch on its date.
mod perfect_kernel_batchminteddispatch;
/// MINTEDKEYS: minted's own keys map to listings' or are dropped, and reach every minted command (`\setminted`,
/// `\inputminted`, `\mint`, `\mintinline`, `\newmint`).
mod perfect_kernel_batchmintedkeys;
/// MINTEDREP: a `\newminted` environment's `\begin` line is told from its first body line by the input line, not its
/// text (row NEWMINTEDREPEATBEGIN).
mod perfect_kernel_batchmintedrep;
/// MINTEDTTFONT: a minted listing is set in fancyvrb's font, typewriter with straight quotes.
mod perfect_kernel_batchmintedttfont;
/// MLN1: names led by their marks read as names (`names_led_by_marks`); OD #1019.
mod perfect_kernel_batchmln1;
mod perfect_kernel_batchmml2;
/// MOVERIGHTVMODE: `\moveleft`/`\moveright` are vertical-mode commands (tex.web §1073), forbidden in a paragraph.
mod perfect_kernel_batchmoverightvmode;
/// MPRBREAKS: mathpartir's `{mathpar}` is a centred paragraph of rule formulas; `\\\\` stacks premise rows.
mod perfect_kernel_batchmprbreaks;
/// MPRLAYOUT: a mathpartir rule is set in display style, its pieces `\mpr@sep` apart, its name above it through the hooks.
mod perfect_kernel_batchmprlayout;
/// MRMABSSECTION: MRM.cls's `\abstract[2][]` sets its text under `\let\section\@abssection` (2506.14995).
mod perfect_kernel_batchmrmabssection;
/// MSCINFER: the MSC edition a classification is stamped with follows its codes (OD #1168).
mod perfect_kernel_batchmscinfer;
/// MSCOUNTLATEX round 3: the LaTeX seam spares a plain document's `\mscount` and `\+`; a pool loaded in a group no
/// longer panics at the group's end.
mod perfect_kernel_batchmscountlatex;
/// MTARG: an `\@maketitle` taking an argument stays live in the replay, else is deposited with `{}` (0801.1806, iaus.cls).
mod perfect_kernel_batchmtarg;
/// MTREDUCE: the kernel asks only whether the class's `\maketitle` runs; a package's prints its binding's marks.
mod perfect_kernel_batchmtreduce;
/// MULTICOLGEOM: `{multicols}` sets the column; geometry's page is the two-column flow's; `{titlepage}` one column
/// (OD #1329).
mod perfect_kernel_batchmulticolgeom;
mod perfect_kernel_batchn1;
mod perfect_kernel_batchn2;
mod perfect_kernel_batchn2r2;
mod perfect_kernel_batchn2r3;
/// NASTYFIND: the file finder looks for a name holding `` ` $ ; | < > " `` as pdflatex does; a `|`-led name runs nothing.
mod perfect_kernel_batchnastyfind;
/// NATBIB: natbib's apalike label `[Maes, 1995]` split at its first `, ` (`\NAT@apalk`), not at its trailing digits.
mod perfect_kernel_batchnatbib;
mod perfect_kernel_batchne1;
mod perfect_kernel_batchne2;
mod perfect_kernel_batchne3;
mod perfect_kernel_batchne4;
mod perfect_kernel_batchne5;
mod perfect_kernel_batchne6;
mod perfect_kernel_batchne7;
mod perfect_kernel_batchne8;
/// NESTPARSE: a formula in the text box of another formula is parsed once, not by every enclosing parse.
mod perfect_kernel_batchnestparse;
/// NEWENVCOMPAT: under `\documentstyle` `\newenvironment` refuses a defined environment, as Perl does.
mod perfect_kernel_batchnewenvcompat;
/// NEXT397: `\astroncite` under the locked `\cite`, aipproc's `\affiliationmark`, elsart.sty's switches, `\verb` in an arg.
mod perfect_kernel_batchnext397;
mod perfect_kernel_batchnl1;
/// NOROOTEASY: `\include` before `\begin{document}` warns as LaTeX and inputs the name as given.
mod perfect_kernel_batchnorooteasy;
/// NOTCANCEL: math_common's `\not` rewrite moves its operand (Perl appendChild), so one pass rewrites every nested `\not`.
mod perfect_kernel_batchnotcancel;
/// NOTELISTS: nested lists enter `\cl@…` once (KPE #1700), and `relocate_footnote` pairs through `Document`'s note
/// index instead of a whole-document walk per note (KPE #1701).
mod perfect_kernel_batchnotelists;
/// NULLDELIM: TeX's null delimiter prints nothing — the fence retry's empty token leaves the parsed tree (OXIDIZED_DESIGN_MATH #22).
mod perfect_kernel_batchnulldelim;
/// NUMBERMATHSYM: a math symbol keeps the `\mathchardef` number it displaces, read where TeX reads an integer (OD #1292).
mod perfect_kernel_batchnumbermathsym;
/// OASICSAUTHOR: the lipics/oasics five-part `\author` whose first argument is a comma list of names is a creator per
/// name, each with the call's affiliations (DG 2026-12-19; 1912.06300).
mod perfect_kernel_batchoasicsauthor;
/// OC1: an author call parts at the `\and` its spelling hides (a macro, a wrapper, a `\csname`), the reading cutting
/// the rehearsed block at its `Sep(And)` events, on each class route (Option C's P1, green before OC1).
mod perfect_kernel_batchoc1;
/// OC1c: an API creator call parts at its own `\and` (acmart's `\author` with no comma, authblk's spelling-test
/// fallback), the reading cutting it inside its `\lx@personname` and the emitter writing a call per piece (OD #993).
mod perfect_kernel_batchoc1c;
/// OMNIHOOK: OmniBus's environment autoloads (`{align}`, `{subequations}`, `{split}`) run `\begin`'s hooks once,
/// after the load.
mod perfect_kernel_batchomnihook;
mod perfect_kernel_batchomnijointauthor;
/// OMNT: the fnsymbol title block of the binding serving the document's class — a versioned fallback's request, a raw
/// class file's base (scrarticle) — KOMA's in both title forms, siamonline's and dmtcs's (OD #851).
mod perfect_kernel_batchomnt;
/// Batch OVERFLOWWRAP: lines the PDF wraps that the HTML scrolled sideways (spverbatim's spaces, listings `breaklines`,
/// acmart's `\showeprint` link).
mod perfect_kernel_batchoverflowwrap;
/// Batch OVERPICSVG: a picture's `svg:text` holds characters only; a text holding a graphic, formula or nested
/// text is one `foreignObject` (overpic's base image), and a label's colour fills its text.
mod perfect_kernel_batchoverpicsvg;
/// Batch OWNFILE: a shipped file named after a bound one is asked for anew in each document.
mod perfect_kernel_batchownfile;
mod perfect_kernel_batchp1;
mod perfect_kernel_batchp1c;
mod perfect_kernel_batchp1e;
mod perfect_kernel_batchp2;
/// P20: Option C P2-0's mechanisms, called by no binding yet — the separator query by meaning
/// (`argument_separators`, `\lx@fm@separators`) and the emitter's cut of a numbered contact call (OD #995).
mod perfect_kernel_batchp20;
/// P21: Option C P2-1 — OmniBus's (inst_support), ptephy's and webofc's `\author` hand the whole list to the reading,
/// which cuts it at its `\and` (webofc: at its `\\` too, the binding's `break_parts_names`); no split by spelling (OD #993).
mod perfect_kernel_batchp21;
mod perfect_kernel_batchp21b;
mod perfect_kernel_batchp21c;
/// P21d: P21's regression on the one-block lists — the reading's shared column read on the column's own ink, not a
/// contact call's text (`\and Bob Baker\institute{Univ B}`, nucl-th0308018; OD #993).
mod perfect_kernel_batchp21d;
/// P21e: P21c's paragraph rule scoped to the block's own level — a paragraph in a box's body (a minipage, a `\parbox`)
/// stays a group (2608.17538, 2402.02104, 2601.03873; OD #993).
mod perfect_kernel_batchp21e;
/// P22: Option C P2-2's pins — OmniBus's (inst_support) and aa's `\institute` lists as their split gives them at the
/// shapes the spelling cuts, kept by P22b's cut by meaning (OD #993/#995).
mod perfect_kernel_batchp22;
/// P22b, P22c: Option C P2-2 by the binding — OmniBus's and aa's `\institute` lists cut first at the kernel's `\and` by
/// meaning, then by spelling, no token rewritten (`split_at_kernel_separators`, the cut eptcs's cells share), one contact
/// call per piece (OD #995).
mod perfect_kernel_batchp22b;
/// P23b: Option C P2-3b — the queue's `author:N` positions count names by the reading's cut at the `\and` family, read by
/// every consumer and the resolver: a whole-list `\author`'s e-mail line one address a name (OD #995).
mod perfect_kernel_batchp23b;
/// P24: Option C P2-4 — eptcs's author block cut where its separators are by meaning (`argument_separators`), not by
/// spelling (OD #991, #995).
mod perfect_kernel_batchp24;
/// P24b: P24's fix round — a separator's own tokens (`ArgSeparator::span`) leave a glued `\end{tabular}` to the table;
/// one field for eptcs's cells and the queue's name reader (OD #991 (8), #993, #995).
mod perfect_kernel_batchp24b;
mod perfect_kernel_batchp25;
/// P26: Option C P2-6 — the stores' `\and` gates read an argument's separators by meaning (`argument_separators`), not
/// by spelling: a rerouted in-place line, a displaced store's list, the numbered store route (OD #995).
mod perfect_kernel_batchp26;
/// P27: Option C P2-7 — authblk's `\author` gates ask the separator query for a kernel `\and` by meaning, and the
/// reading's `annotate=run:<cap>` counts `\author` calls (OD #993, #995).
mod perfect_kernel_batchp27;
/// P27b: Option C P2-7's S8 half — a no-block flush holding a class's row contact (`_share`) is written by the emitter;
/// `share_row_contacts` deleted (OD #901).
mod perfect_kernel_batchp27b;
/// P28: Option C P2-8a — IEEEtran's `\author` reads the body by meaning before its route and grid: a document macro
/// holding names blocks, `\and` or `\\` expanded (`blocks_as_printed`), a block command's `\let` copy, the grid's
/// columns by the separator query (OD #128, #995).
mod perfect_kernel_batchp28;
/// P3: Option C P3 — a name a macro call prints with its marks is written as the call whole (its expansion), never by
/// text nor from inside the call with the marks argument as the name's text (OD #993).
mod perfect_kernel_batchp3;
/// P5a: an `\IEEEmembership` grade is the reading's contact event, its owner the name it follows, however spelled
/// (OD #1016).
mod perfect_kernel_batchp5a;
/// P5b: a call or column printing only a collaboration framed for the names before it is their contact, its framing
/// read from the digested line (OD #967).
mod perfect_kernel_batchp5b;
/// P5c: `placed_contact_owner`'s surname match reads the queued names as they print, the rehearsal's words (OD #495).
mod perfect_kernel_batchp5c;
/// P6b: one collaboration vocabulary, one remark predicate (`collaboration_remark`): a name's remark speaks for a group
/// in any of its spellings.
mod perfect_kernel_batchp6b;
mod perfect_kernel_batchp6e2;
mod perfect_kernel_batchpageregs;
mod perfect_kernel_batchpanic397;
/// RG1: a `\par` in a text group opened mid-paragraph keeps the paragraph, as Perl's open-brace box.
/// PARANOIDIN: a confined conversion (an archive input, `--paranoid-input`) reads only from its roots; OD #1183.
mod perfect_kernel_batchparanoidin;
/// PASJBIBLABEL: a class whose `\@lbibitem` never typesets the label (pasj) digests it as the entry's data.
mod perfect_kernel_batchpasjbiblabel;
mod perfect_kernel_batchpb;
/// PC3: two false undefined-command Errors of the frontmatter rehearsal — a title-code command after an e-mail
/// keeps its argument (pazh), a class's own `\email` reads its argument unexpanded (1802.01191); OD #983.
mod perfect_kernel_batchpc3;
/// PDFPRIM: pdfTeX's operand readers — optional spaces, `scan_action`, the font queries, the missing colour stack action and
/// font identifier.
mod perfect_kernel_batchpdfprim;
/// PGF1007: calc `\let`s `\real` and `\ratio` to `\relax` only when undefined, so a document's own stands (OD #1007).
mod perfect_kernel_batchpgf1007;
/// PGFATFNPT: pgf's `@`-functions scan an operand as `#1pt\relax`, so a `\@gobbletwo` ending it takes the `pt`
/// (KNOWN_PERL_ERRORS 1500).
mod perfect_kernel_batchpgfatfnpt;
/// PGFFIX: a pgf picture's box carries pgfsys's trim kerns; pgfmath reduces at a `)` with no `(` and goes on
/// (KNOWN_PERL_ERRORS #1484, #1485).
mod perfect_kernel_batchpgffix;
/// PGFMATHSP: pgfmath computes on scaled points as pgf does, its digits pdflatex's (OD #1229).
mod perfect_kernel_batchpgfmathsp;
mod perfect_kernel_batchphantom;
/// PHYSOPBARE: physics' `\trace`, `\Trace`, `\rank`, `\erf`, `\Residue` are plain operators; `\tr` is `\opbraces{\trace}`
/// (OD #1263).
mod perfect_kernel_batchphysopbare;
/// PHYSOPBRACES: physics' public `\fbraces`, `\opbraces`, `\trigbraces` around a document's own operator (OD #1258).
mod perfect_kernel_batchphysopbraces;
/// PHYSOPTNEST: a physics `[…]` that runs away at an extra `}` keeps its formula whole (OD #1265).
mod perfect_kernel_batchphysoptnest;
/// PICCAP: a caption in a box in a picture goes to its own float when it alone can; the picture stays whole (OD #529).
mod perfect_kernel_batchpiccap;
/// PICDEPTH: a picture with a `baseline` keeps TeX's height and depth, and a `{picture}` places it by them.
mod perfect_kernel_batchpicdepth;
/// PICLABELS: picture labels and lines as TeX draws them — the current colour strokes, font runs are `tspan`s of one
/// `svg:text`, a `\makebox[W]` label anchored on W, pgfmath's `0.` written as a number (OD #1299).
mod perfect_kernel_batchpiclabels;
/// PICPOST: the arrowheads of a picture's vectors and PSTricks objects, and a picture alone in a display (OD #1525,
/// KPE #1526).
mod perfect_kernel_batchpicpost;
/// PICSVG: a LaTeX picture drawn on one basis (the engine's 100-dpi pixels in a 96-dpi `svg`), a label's
/// `foreignObject` spanning TeX's box, a `\vbox` label set at its `\hsize` (OD #1332, KPE #1486, #1487).
mod perfect_kernel_batchpicsvg;
/// PKGHEADER: a package of its own name that its header says is a bound one is read as that package (OD #1560).
mod perfect_kernel_batchpkgheader;
/// PLACEFIX: run 397's placement rulings — a BibTeX month macro warns, a theorem in an abstract dissolves, a nomenclature
/// keeps its box, a bibliography floats out of a float or heading (OD #1096-#1099).
mod perfect_kernel_batchplacefix;
/// POSTIMG: one picker of a graphic's file for the box, the window and the page (OD #1569, #1570).
mod perfect_kernel_batchpostimg;
/// POSTLINKS: a reference in a toc copy notes no referrer; a glossary entry's id has no whitespace and is unique.
mod perfect_kernel_batchpostlinks;
/// PRESBXc: the fail-safes of the title's marks; the lock's refusal record follows a `\let` of `\maketitle` alone.
mod perfect_kernel_batchpresbxc;
mod perfect_kernel_batchpsf1;
/// PSFILEHSIZE: a `psfile=` special's bare `hsize`/`vsize` are dvips's clip window, a `viewport` clip where it cuts ink.
mod perfect_kernel_batchpsfilehsize;
/// PSFILELAST: a `\special{psfile=…}`'s last value is read (a name last is a graphic, a key last kept); OD #1282.
mod perfect_kernel_batchpsfilelast;
/// PSTNODE: a `\psclip` clips and dots are filled in the page (svg.rs); the pst-node and pst-pdf rows are `graphics-tikz/`.
mod perfect_kernel_batchpstnode;
/// PURE: a personname holds the name alone; every mark on it is its note's `mark`, consumed by the contact it labels, or
/// a mark-only note after it (DG 2026-11-16).
mod perfect_kernel_batchpure;
/// QA14A: a `\parbox` sets `\hsize` and `\linewidth` only, `\textwidth`/`\columnwidth` the page's; KPE #1273.
mod perfect_kernel_batchqa14a;
/// QA14 K2: a list sets latex.ltx's `\list` registers, its line narrowed by its margins; `{adjustwidth}` is one.
mod perfect_kernel_batchqa14k2;
/// QA14 K4: the extsizes classes' `\parindent` is their size file's.
mod perfect_kernel_batchqa14k4;
/// QA47A: `\begin{document}` runs the kernel's begin-document lists, so `cmd/<name>/<hook>` hooks patch TeX macros;
/// a binding's hook is a counted Warning (BM Q3.3).
mod perfect_kernel_batchqa47a;
mod perfect_kernel_batchqa47ra;
/// QA47RB: pdfTeX's `\showstream` (expl3's `\tex_showstream:D`, `\ShowHook`'s stream); a family register's value is
/// expanded first (tex.web §577 `scan_font_ident`).
mod perfect_kernel_batchqa47rb;
mod perfect_kernel_batchqa76a;
mod perfect_kernel_batchqab57;
/// QAB8 (QA26): the glue between two paragraphs is `--ltx-skip-before` on the second; OD #1050.
mod perfect_kernel_batchqab8;
/// QAPRELOAD: a class binding loads xcolor with its class's options; no `table` preload puts array before ltxutil.
mod perfect_kernel_batchqapreload;
mod perfect_kernel_batchqbeziersep;
mod perfect_kernel_batchr1;
/// R2A: a name's request leaves its mark where it printed; one settle step pairs it by key; OD #1061, #1062.
mod perfect_kernel_batchr2a;
/// R423FIX: four run-423 regressions — collcell in a `\multicolumn`, hyperref under active `<`/`>`, AmS-TeX `\comment`,
/// theapa's natbib label forms; OD #1203.
mod perfect_kernel_batchr423fix;
/// RA0: a title-code definee declared with no parameters (`\newcommand`'s `[0]`) is taken by the name it follows;
/// OD #983.
mod perfect_kernel_batchra0;
/// RAWBIND2: an old copernicus.cls copy gets its English section names when babel loads `nil`; OD #1273.
mod perfect_kernel_batchrawbind2;
/// RAWDEFW: the CLI raw-loads unbound packages and classes by default; OD #1080.
mod perfect_kernel_batchrawdefw;
/// RB1, RB1c: REVTeX's `\maketitle` switches off an author block the document repeats after it, from its first
/// `\author` on (revtex4_cls.rs `switch_off_author_block_after_maketitle`).
mod perfect_kernel_batchrb1;
mod perfect_kernel_batchrc1;
/// RC2MISCFIX: a title-page deposit dropped for its errors closes the groups it left open; math ids survive the parse
/// kludge's script rebuild and an XMText's rewrite into a table.
mod perfect_kernel_batchrc2miscfix;
/// REFSTEPCAT: the kernel's steps hand on the counter's name in letters, so cleveref's prefix and `\ifx` readers match.
mod perfect_kernel_batchrefstepcat;
/// REG423A: run 423's binding regressions: revtex3 `\]`, a natbib label's control character, manyfoot's series
/// command, `\author`/`\title` in a PDF string.
mod perfect_kernel_batchreg423a;
/// REGBIND: bindings define the macros their class or package defines (OD #1036 keeps the Error for undefined ones);
/// cleveref's first-aid `\ltx@label` repair; pdfcomment's soulpos registers.
mod perfect_kernel_batchregbind;
/// REGCHEM: a `\ce` formula holding a macro that expands to a math shift is mhchem's own output.
mod perfect_kernel_batchregchem;
/// REGFIXA: v0.8.0 regressions — amstex.sty's old-form matrices, fdsymbol's symbols, mlbib's `\citeauthoryear` labels.
mod perfect_kernel_batchregfixa;
/// REGFIXB: an `\halign` that `\lastbox` took is a box and ends no paragraph (easytable/easybmat's peel).
mod perfect_kernel_batchregfixb;
/// Batch REGFIXC: natbib's repeat-load Option clash from our bindings' own loads.
mod perfect_kernel_batchregfixc;
/// REGFIXD: a renamed copy of amsppt.sty takes the amsppt binding; a self-redefining value is no value; amsfonts'
/// `\newsymbol` in the body.
mod perfect_kernel_batchregfixd;
/// REGFIXE: only a parameterless `\@subjclass`/`\@keywords` is amsart's stored value (edpsmath.cls); thmtools loads
/// thm-kv, thm-autoref and thm-listof.
mod perfect_kernel_batchregfixe;
/// REGFIXF: the ACM classes' `\citeauthoryear` labels under the locked robust `\cite` (`\start@cite23`).
mod perfect_kernel_batchregfixf;
/// REGFIXG: a raw class's own `\@author` helper with parameters (bullsrsl.cls) reads every replayed `\author` call.
mod perfect_kernel_batchregfixg;
/// REGFIXH: a class binding shares another binding's definitions as code, not as a load of a file its class never loads
/// (svjour3's svjour.cls, emulateapj's emulateapj.sty: the paper's copies stay unread).
mod perfect_kernel_batchregfixh;
/// REGFIXI: thin bindings' v0.8.0 regressions — amsppt's roster items under plain AmS-TeX, a prefix-matched shipped
/// IUCr class, backref's `\BR@backref`, array's `\@arrayleft`.
mod perfect_kernel_batchregfixi;
/// REGFIXJ: `\end{document}` carries latex.ltx's tail (`\@checkend{document}\clearpage…\endgroup`) for the hooks that
/// scan it (ltxutil's `\rvtx@enddocument@patch`).
mod perfect_kernel_batchregfixj;
/// REGFIXK: a `\bibitem` label's cite-printed forms are expanded at the `\bibitem` as `\@lbibitem`'s `\write`; `\text`
/// reads its argument at the cell's alignment count.
mod perfect_kernel_batchregfixk;
/// REGFIXL: ulem's declaration (`\ul` from `\useunder`) ends with its group, a cell's or a `\multicolumn` body's end.
mod perfect_kernel_batchregfixl;
/// REGFIXM: bindings keep the names their real files define and documents extend (elsarticle's `\@fnotes` and
/// `\endfrontmatter`, amsart's `\@setauthors`, newtxmath's `\ntxmath@scaled`, amsrefs' ifoption load); the cvpr/iccv
/// bindings read a renamed copy raw.
mod perfect_kernel_batchregfixm;
/// REGFIXN1: deluxetable's `\enddata` resets its flag by a primitive (an AASTeX `D` cell's reader expands); revtex's
/// hyperref preload unmarks its iftex; `\robustify` of a `\protected` macro is a no-op; `\@testopt` peeks past spaces.
mod perfect_kernel_batchregfixn1;
/// REGFIXN2: the daj binding loads no lastpage beside its copy's totpages; an undefined latin1 byte is inputenc's robust
/// `\PackageError`, gobbled in a PDF string; lipics loads comment.sty from v2019 on.
mod perfect_kernel_batchregfixn2;
/// REGFIXO: four v0.8.0 Fatals — hyperref's PDF strings, amsmath's `\start@align` by name, the extensible arrows in a
/// `\protected@edef`, a `{restatable}` inside a document's environment.
mod perfect_kernel_batchregfixo;
/// REGFIXP: a name's run after a parameterless macro; SIunits leaves siunitx's free commands free; a restated theorem
/// numbered by its stepped counter; amsppt's `\endroster` inside a group.
mod perfect_kernel_batchregfixp;
/// REGFIXQ: a paper's renamed copy is read once, where its binding reads its own file; a copy routed to a loaded binding
/// is read; a binding's option, borrowed amsthm and fancyhdr fields are what the copy finds, as in TeX.
mod perfect_kernel_batchregfixq;
/// REGFIXR: a package's `{gather}` over `\start@gather`, a sub-caption label under a shipped caption3 v1.8h, amsmath's
/// `\displ@y@`, a pre-class `\fig` under AASTeX 5.x/emulateapj, a `{restatable}` environment named by a macro, bmcart
/// ids as characters.
mod perfect_kernel_batchregfixr;
/// REGFIXR2: a package's `{gather}` end runs (text after the display, a group it closes), a sub-caption label from
/// caption3 v1.8h's option lists.
mod perfect_kernel_batchregfixr2;
/// REGFIXS: a title-code `\let` to a command reading arguments reads them in the rehearsal (rims02e's `\let\mail\thanks`);
/// an EPL `\institute` legend's note prints its `\inst` mark under the class's title meaning.
mod perfect_kernel_batchregfixs;
/// REGFIXU: a stand-in binding's dependency scan of the shipped class runs after the copy's read (TeX's order).
mod perfect_kernel_batchregfixu;
/// REGFIXV: the URL readers expand under the ambient `\protect` (babel shorthands read in a footnote), and `\href` lets
/// the active `~` to `\hyper@tilde`.
mod perfect_kernel_batchregfixv;
/// REGFIXW: a Latin-1 character captured before `[utf8]{inputenc}` keeps its meaning (arxiv.sty's `\crefformat{section}{§…}`).
mod perfect_kernel_batchregfixw;
/// REGFIXX: amsart's `\@setthanks`, which a document's own `\@setauthors` calls as the class's ends.
mod perfect_kernel_batchregfixx;
/// REGREHEARSE: LOSTF's rehearsal under the author markup — a title-code command's assignments are no declaration of the
/// block, OmniBus's `\orcid` one ORCID call; OD #941.
mod perfect_kernel_batchregrehearse;
/// REGTAILA: a wrapped `\newtheorem` start ends with the binding's own end; siunitx `S` cells led by a robust
/// `\centering`; `\mathchoice` sized by its style's branch.
mod perfect_kernel_batchregtaila;
/// REGTAILB: a braced file name (`\include{{./x}}`), amsgen's `\RIfM@`, breqn's load-time `^`/`_` catcodes, tipa's
/// accented letter in a formula, a list label that is the author's own `\fnum@<counter>`.
mod perfect_kernel_batchregtailb;
/// REGTAILC: a document only PDF output reads (`\begin{document}` in an open `\ifCLASSINFOpdf`/`\ifpdf` branch) is a
/// pdflatex one; a phantom among siblings keeps its height.
mod perfect_kernel_batchregtailc;
/// REGTAILD: under amsthm a `\relax` counter argument names no counter; sidecap's floats are the kernel's figure and
/// table; mathtools' paired delimiters are robust.
mod perfect_kernel_batchregtaild;
/// RELWF0: a conversion with no TeX tree, as a release artifact runs there (tools/artifact_check.sh `notex`); the
/// row NOTEX-L3BACKEND.
mod perfect_kernel_batchrelwf0;
/// RESTATELABEL: thmtools' `label=` theorem key keeps its label under cleveref's `\label[type]`.
mod perfect_kernel_batchrestatelabel;
/// RESTATEOPT: a `{restatable}` theorem's option passed braced (thm-restate.sty:153); a collcell cell read past the end
/// of an `\input` file (tex.web §362).
mod perfect_kernel_batchrestateopt;
/// RG1: a `\par` in a text group opened mid-paragraph keeps the paragraph, as Perl's open-brace box.
mod perfect_kernel_batchrg1;
/// RHAIHOOK: a Rhai hook body takes Perl's arguments (`|stomach, whatsit|`, `properties: |stomach, x|`).
mod perfect_kernel_batchrhaihook;
/// ROWCOLOREMPTY: the page paints a coloured row of a math array whose cells are empty (2110.06084).
mod perfect_kernel_batchrowcolorempty;
/// RUNAWAY395 round 3: a paper's own old `pgfrcs.code.tex` takes TeX Live's `\Provides…RCS{name}` calls (1301.4975).
mod perfect_kernel_batchrunaway395;
mod perfect_kernel_batchrv1;
mod perfect_kernel_batchs5;
/// SALTA2 (DG D-49): a lock takes hold at the class declaration; before it the document's own definition goes through.
mod perfect_kernel_batchsalta2;
/// SBX1: the 2605/2606 sandbox reruns' regressions — linenoaa's `{multline}`, fairmeta's one `\author{}`, group authors.
mod perfect_kernel_batchsbx1;
/// SBX419A: a displaced store's argument holding entry markup its title page defines where it prints the store (melba's
/// `\num`) stays the class's text.
mod perfect_kernel_batchsbx419a;
/// SBX419B: a UTF-8 character written as caret bytes (`^^e2^^80^^93`) is one character under utf8 input.
mod perfect_kernel_batchsbx419b;
/// SEP1: the rehearsal binds a `\let` copy of `\and`, `\\`, `\thanks` or `\footnote` by its meaning, as the command it
/// copies (`\let\nx\and` parts the names; OD #994).
mod perfect_kernel_batchseclua;
mod perfect_kernel_batchsecr;
mod perfect_kernel_batchsep1;
/// SETCOPY: a `\let` copy of a locked frontmatter setter taken before the refused redefinition is the setter as it
/// stood then; OD #1078.
mod perfect_kernel_batchsetcopy;
/// SHCOPY: a shared note is one note in the XML; each other mark carries its pop-up hidden in the HTML.
mod perfect_kernel_batchshcopy;
/// SHMARK: a creator's note carries the mark it prints, never repeated in its text; a mark on a name is a copy of the
/// note it marks; no affiliation-linking mark (DG rulings 1-3 of 2026-11-16, OD #1053).
mod perfect_kernel_batchshmark;
/// SHOWTHE: `\showthe` reads its operand as `\the` does, shows it in the log or an open `\showstream`, typesets nothing.
mod perfect_kernel_batchshowthe;
mod perfect_kernel_batchshrest;
/// SIUNITDRC: a declared unit's collapse lets `\protect` be `\@unexpandable@protect`, so a robust or
/// optional-argument command in its body is typeset, not expanded.
mod perfect_kernel_batchsiunitdrc;
mod perfect_kernel_batchsiunitprescat;
/// SIUNITROBUST: a declared unit's body is expanded partially, so a protected command in it is typeset, not read
/// expand-only.
mod perfect_kernel_batchsiunitrobust;
/// SIUNITXFATAL: a siunitx unit whose expansion loops stops the reading, its Fatal propagated as in Perl's binding (R35.A).
mod perfect_kernel_batchsiunitxfatal;
mod perfect_kernel_batchsiuraw;
/// SMALLREGR: a phantom's width in a script is written in the script's `em` (PHANTOMSCRIPTEM).
mod perfect_kernel_batchsmallregr;
/// SNJNLRAGGED: sn-jnl's `\raggedleft`/`\raggedright` let no `\\`, so a ragged last column's `\\` ends its row.
mod perfect_kernel_batchsnjnlragged;
/// SPANNED: a math array's covered cells are omitted, `\bordermatrix`'s fences too; post skips none (OD #1171).
mod perfect_kernel_batchspanned;
mod perfect_kernel_batchspantable;
mod perfect_kernel_batchspconf;
/// ST1: RED catalog repros already matching their `expect` on int159a, green rows of two concern tables.
mod perfect_kernel_batchst1;
/// ST3: a document converted after others on one thread (a persistent cortex_worker's papers) is the document alone.
mod perfect_kernel_batchst3;
/// STREAMLOOPFATAL: streaming on a loop-limit Fatal keeps the absorbed fragments and finishes them; the cheap
/// partial is the memory stop's (DG 2026-12-18; OD #1326).
mod perfect_kernel_batchstreamloopfatal;
/// STRMWARN: a streamed conversion warns once per failing formula, as the eager one does (OD #1132).
mod perfect_kernel_batchstrmwarn;
/// SUBFILEGROUP: `\subfile` loads its file in subfiles.sty's `\begingroup … \endgroup` (OD #1288).
mod perfect_kernel_batchsubfilegroup;
/// SVGNEST: a picture nested sixty deep in the labels of pictures builds its page.
mod perfect_kernel_batchsvgnest;
/// SVGPXEM: a top-level pgf or xy-pic `svg:svg` is sized in root em, its baseline shift too (OD #1300).
mod perfect_kernel_batchsvgpxem;
/// SVGSIZE: a PDF drawn as an SVG has TeX's size, 96 px to the inch, and each page its own box.
mod perfect_kernel_batchsvgsize;
/// SVJOURCLO: a paper's svjour.cls copy finds its journal option file (svepj.clo, svcmp.clo, svglobal.clo) where TeX finds
/// none: a binding answers, and a file that exists is read as before.
mod perfect_kernel_batchsvjourclo;
mod perfect_kernel_batchta1;
/// TABBINGA: inside `tabbing`, `\\` is the kernel's `\@tabcr` with our row end, and `\a` is rebound only while it is
/// the kernel's (KPE #1355).
mod perfect_kernel_batchtabbinga;
mod perfect_kernel_batchtacthmnum;
/// TCILATEXAMS: tcilatex.tex 2.5's last section (`\stackunder`, the `\Q…` fractions, `\Sb`) is defined whatever was loaded
/// before it (DG 2026-12-09, OD #1278).
mod perfect_kernel_batchtcilatexams;
/// TEAMAUTH: a team the author line enumerates is an author (DG 2026-11-27, OD #459).
mod perfect_kernel_batchteamauth;
mod perfect_kernel_batchtheapa;
mod perfect_kernel_batchthmedpsres;
/// TIPA2896: LaTeXML PR 2896's tipa, extraipa and T3 bindings (extraipa's marks, `\textipa` phonetic text, xunicode
/// slots).
mod perfect_kernel_batchtipa2896;
mod perfect_kernel_batchtitlefig;
/// TITLESEC: a titlesec format applies only while titlesec holds the command; a later `\@startsection` definition or
/// sectsty's load gives it back to LaTeX (OD #1143, KPE #1317).
mod perfect_kernel_batchtitlesec;
/// TUFTE2: a renamed tufte-common.def takes the binding by its `\ProvidesFile`.
mod perfect_kernel_batchtufte2;
/// TWOCOLPAGE: the line registers are the page — `\columnwidth`/`\hsize`/`\linewidth` as latex.ltx sets them at
/// `\begin{document}` and `\twocolumn`/`\onecolumn`, a two-column class's declared page its `\textwidth` (OD #1329).
mod perfect_kernel_batchtwocolpage;
mod perfect_kernel_batchtxwd;
mod perfect_kernel_batchunc;
mod perfect_kernel_batchundefstubid;
/// UPS1: the upstream LaTeXML master commits since #2833 (frames padded as TeX draws them, #2820).
mod perfect_kernel_batchups1;
/// URLDOIPROVB: under the ar5iv preload, a url.sty command's runaway where only the preload supplied url.sty is a
/// Warning, arXiv's build having dropped hyperref on error (2103.11008, 1512.08409; OD #588).
mod perfect_kernel_batchurldoiprovb;
/// VARW: a varwidth box measures its widest line (algxpar-doc, 2401.12710); KNOWN_PERL_ERRORS #1234.
mod perfect_kernel_batchvarw;
/// VERBSTYTAB: a tab in verbatim.sty's readers is an obeyed space, `␣` under `{verbatim*}` (1605.07330).
mod perfect_kernel_batchverbstytab;
/// VREFCLEV: after varioref, cleveref's `\vref` family are the binding's page-less `\cref` forms (OD #1144).
mod perfect_kernel_batchvrefclev;
mod perfect_kernel_batchw3ra;
mod perfect_kernel_batchw3rb;
mod perfect_kernel_batchw3rc;
mod perfect_kernel_batchw3rd;
mod perfect_kernel_batchw3rg;
/// W4: colortbl's `\arrayrulecolor` colours each border side as the rule is drawn (#773); OD #1025.
mod perfect_kernel_batchw4;
/// WRCLINC: a `\write` to a closed, never-opened or stale-`false` stream reaches the log; a raw definitions load puts
/// `INCLUDE_STYLES` back unchanged (`localrawstyles`' "searchpaths").
mod perfect_kernel_batchwrclinc;
/// WRONGFIX: four wrong, invented or mis-linked frontmatter marks (a note before a name, a typed symbol no name prints,
/// a mark character inside a name's bracket, an elsarticle `\cortext` reached through `\author[…]` keys).
mod perfect_kernel_batchwrongfix;
/// XMREFWALK: an `XMRef` the math parser's id snapshot misses takes no walk of the whole document.
mod perfect_kernel_batchxmrefwalk;
/// XYMEASURE: `\xymatrix@measureit` feeds its sizes through xymatrix.tex's hooks, so `@!`, `@!0`, `@!R`, `@!C`,
/// `@!=<dim>` take effect.
mod perfect_kernel_batchxymeasure;
/// XYSTACKSIZER: `\overset`, `\underset`, `\overunderset` and `\stackrel` measure as `\mathop…\limits` stacks them
/// (tex.web §750), not as the sum of their parts; the x-arrows keep their summed size (row XARROWPAD).
mod perfect_kernel_batchxystacksizer;
mod perfect_kernel_batchz1;
mod perfect_kernel_batchz14;
mod perfect_kernel_batchz18c;
mod perfect_kernel_batchz18d;
mod perfect_kernel_batchz18e;
mod perfect_kernel_batchz18g;
mod perfect_kernel_batchz18h;
mod perfect_kernel_batchz18i;
mod perfect_kernel_batchz18k;
mod perfect_kernel_batchz18l;
/// Z18o: bundle int155a's REDs — an unmarked line's stopgap carrier no e-mail owner, a mailbox link line an e-mail, a
/// marked whole-bracket piece no name, the own `\email`'s runaway; OD #992, #991, #983.
mod perfect_kernel_batchz18o;
/// Z18o2: the stopgap tag's scope — a run that is a whole group in print keeps its owner, the flush's Link step reads the
/// tag; OD #992.
mod perfect_kernel_batchz18o2;
mod perfect_kernel_batchz2;
mod perfect_kernel_batchz3;
mod perfect_kernel_batchz4;
mod perfect_kernel_batchz4b;
/// ZREFCLEVER: zref-clever's `\zcref` names its target's type and number, the names put on the labelled object (issue
/// 1343; OD #1309).
mod perfect_kernel_batchzrefclever;
mod perfect_kernel_gemini;
mod pgfkeys_native_accessors;
mod raw_class_stores_reroute_to_frontmatter;
mod stream_a_recall;
mod svg_nested_picture;
mod sweep125_roots;
mod wrapstuff_inline_float;

/// Guards for the sandbox-arxiv-2605 rerun regression clusters (2026-09-19).
/// Each reproduces a cluster of arXiv papers that regressed against the
/// 2026-08-23 baseline and asserts the fix. Root-cause notes:
/// `~/data/pk_agents/w23/regress_2605/CLUSTERS.md`.
#[cfg(test)]
mod regress_2605_clusters;

/// The TeX Live 2025 class census (2026-09-24, `docs/perfect_kernel/archive/LEDGER_PHASE56_2026-09-27.md`):
/// every TL class in a hello-world document, raw-loaded. Each guard is the
/// minimal repro of one failure cluster among the usable classes.
mod class_census;
mod perfect_kernel_batchfigrows;
mod perfect_kernel_batchplainatbegin;
mod perfect_kernel_batchrawtexbytes;
