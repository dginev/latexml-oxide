## Rows

Residuals found by AUTOREFSELF's two rounds and their review (REV_AUTOREFSELF probes q01-q20); each is the same on main
(main cbb4cba440f) or a residual of OXIDIZED_DESIGN_DIVERGENCES #1289's check.

v0.8.1:

  - AMSNONUMLABEL — [kernel] a `\label` on an amsmath `\nonumber` row (`\begin{align}\label{a} x &= 1 \nonumber \\ y &=
    2\end{align}`) stays on that unnumbered row, which has no tag of its own: `tie_held_tags` gives its references the
    enclosing subsection's tag (with a self-naming `\subsectionautorefname`, " 1.1" and its held Error:recursion),
    where pdflatex (0 `!`) prints "See 1 and Equation 1": amsmath carries the label to the next numbered row. Wrong
    visible content: 2208.01343 (its second Error). Review probe q18_nn; 2

v0.8.2:

  - AUTOREFCYCLE — [binding] the autoref name check (`names_itself`, an alias walk) does not see two loops that
    pdflatex survives unless an `\autoref` prints the name, and that are Fatal here at the first target: (a) a
    longer body naming a self-naming name, `\renewcommand{\sectionautorefname}{\sf \sectionautorefname}
    \renewcommand{\subsectionautorefname}{\sf\sectionautorefname}` (Fatal Stomach:MemoryBudget); (b) a conditional
    whose taken branch names itself, `\def\subsectionautorefname{\ifx\foo\undefined\sf\subsectionautorefname\else
    Sub\fi}` (Fatal Timeout:PushbackLimit, review q19); (c) suspected, unprobed: a self-mention in an expanding
    conditional's test (`\def\x{\if\x aA\fi}`) counts as inside the conditional; and a `\let` to a conditional in a
    name's body (`\let\myif\iftrue`, review P1, pre-existing) opens a conditional depth, so a later self-mention
    counts as conditional. (a) needs the walk to follow every
    unconditional macro of a body, (b)-(c) a runtime bound on the held tag's digestion. Synthetic; 2
  - SECTNAMETITLE — [kernel] a section title composes `\<type>name`, which LaTeX's `\@sect` never prints
    (`\lx@format@title@@` → `\lx@fnum@@`, Perl Base_Utility.pool.ltxml:1098-1104, Perl the same):
    `\def\sectionname{Sec}` gives the title "Sec 1 Intro" where pdflatex prints "1 Intro" (review f10), and a
    self-naming `\def\sectionname{\sf\sectionname}` errs once at the title where pdflatex is clean (f02; `report`'s
    `\section` f12). Invented visible content; no corpus witness. Synthetic; 2
  - AUTOREFDELIM — [binding] a delimited autoref name, `\def\equationautorefname~#1\@empty\@empty\null{Eq. (#1)}`,
    which hyperref's `~<number>\null` feeds, prints "Eq. ( )1" in the autoref tag. Synthetic; 1

LONG_TAIL:

  - AUTOREFSELFOVER — [binding] the autoref name check declines a name that ends in pdflatex, printing " 1.1" and an
    Error:recursion where pdflatex prints "See Sub 1.1.": a self-mention in a macro-level conditional's branch
    (`\def\subsectionautorefname{\ifdefempty{\foo}{Sub}{\subsectionautorefname}}`, `\@ifundefined`, `\ifthenelse`;
    RED repro `cross-references/autoref_name_in_macro_conditional`), inside a `\def` body (`\gdef\y
    {\subsectionautorefname}Sub`) or as `\let`'s second operand (`\let\y\subsectionautorefname Sub`; review v11,
    `\def\subsectionautorefname{Sub\let\y\subsectionautorefname}`, pdflatex "See Sub 1.1.", main cbb4cba440f 0 E, ours 1 E
    " 1.1"), and suspected (review N1, contrived): `\noexpand\def\x` counts `\x`, the operand of the `\def` that
    `\noexpand` read. Fix shape: skip a
    `\def`/`\gdef` body and `\let`'s `=`-optional second operand in `names_unconditionally`; macro-level conditionals
    need expansion. Synthetic; 1
  - AUTOREFHELDROLELESS — [binding] for a self-named type every tag is held, and the role-less tag has no role, so
    `tie_held_tags` never ties it: another diagnostic inside it (an undefined macro in `\the<counter>`) is held for
    good where it used to be raised at the target; the caption usually raises it anyway. Suspected (review N1,
    unprobed). Synthetic; 1

## Closes

- AUTOREFSELF (an autoref name that expands without end is not run at its targets, and errs once per target an
  `\autoref` prints; a caption or title name that does errs once per caption or title that prints it; OXIDIZED_DESIGN_DIVERGENCES #1289, KNOWN_PERL_ERRORS #1438; guards
  `perfect_kernel_batchautorefself`)
- AUTOREFCYCLE's two-step cycle and alias part (`\def\figureautorefname{\tableautorefname}` and back; a name aliasing
  a self-naming name; the binding's `\enumiautorefname` → `\itemautorefname`; guards
  `perfect_kernel_batchautorefself::{two_name_cycle_is_not_run, name_aliasing_a_self_named_name_is_not_run,
  item_name_through_binding_alias_is_not_run}`)
