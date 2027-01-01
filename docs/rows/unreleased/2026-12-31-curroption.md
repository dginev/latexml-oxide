## Rows

v0.8.1:

  - BICAPTIONSECOND — [bindings] `\usepackage{bicaption}` with `\bicaption{First words}{Second words}` keeps the first caption
    only, no message (lost text, as before). `\bicaption` stands in 13 of 35,942 papers, one loads the package; 1

v0.8.2:

  - CAPTIONPASSEDLATE — [bindings] `\PassOptionsToPackage{font=it}{caption}` between `[caption=false]{subfig}` and
    `\usepackage{caption}` has no effect; pdflatex sets italics. `apply_repeat_options` (`binding/content.rs`) takes
    `\opt@caption.sty` for options already run, though this load is the first (`first_load_due`). As before; 1
  - CAPTIONSTYLEOWN — [bindings] `\DeclareCaptionStyle{ms}{labelsep=endash}\captionsetup{style=ms}`: the style is not applied
    (":" for "–"), as before. `\DeclareCaptionStyle` stands in 233 of 35,942 papers, most in shipped style files; 1
  - EXECOPTIONSNIL — [engine] `\ExecuteOptions` while `\CurrentOption` is `\@nil` (after geometry loads): TeX errs there and
    leaves it empty (latex.ltx:18615 stops at the first `\@nil`); ours gives `\@nil` back and errs at the next use, or not at
    all. And a request for a package the real class had loaded (natbib under revtex4-2) empties the macro, TeX keeps it: the
    comment in `apply_new_options_on_reload` says "is the load", it "may be". No paper seen; 1

  - EPTCSEMAILFONTSIZE — [bindings] eptcs: `\email{\fontsize{8}{9}\selectfont a@b.c}` in `\author` is an undefined `\@nil` Error at
    `\maketitle`; pdflatex none. `\small` there is right. Not `\CurrentOption`'s `\@nil`. Site: `eptcs_cls.rs:59`
    (`\lx@address@urlfont`); the reader that errs is not found. Witness 1506.03556 (0 Errors on 0.8.0,
    though this small case errs there too); 1

## Notes

- PROCESSOPTIONSXNAME: in a `\DeclareOptionX` key's code `\CurrentOption` is empty (0.8.0: `unknownkeyserror`); pdflatex has the key's name (xkeyval.sty:110-116). No paper seen.
- KEYOPTIONKEPT: after `[labelsep=period]{caption}`, `{subcaption}`, `{todonotes}` the macro holds the option until the next load; pdflatex has it empty. `ProcessKeyOptions!` follows the kernel's rule.
- CLASSOPTIONTWICE: `\ProcessOptions*` in a class runs each of its options twice (Perl too); latex.ltx:18573-18586 leaves the class list out when a class is read. No paper seen.
- CVPRCAPTIONGUESS: `cvpr_sty.rs` asks for caption and subcaption whether or not the paper's cvpr.sty does, so after `[caption=false]{subfig}` captions are caption's "Fig. 1:" (0.8.0 the same). No paper seen.

## Closes

- CURRENTOPTIONKEPT: `\CurrentOption` is emptied as a package or class starts to load and after `\ProcessOptions`, and `\ExecuteOptions`
  puts back the option it found (latex.ltx:18829, :18595, :18609-18615; `binding/content.rs`). Guards: rows
  `loader/{current_option_is_emptied_as_the_next_package_loads,current_option_is_empty_after_processoptions,`
  `executeoptions_gives_the_option_back,a_class_asks_for_a_package_our_binding_loaded_first}`.
