  - **A definition whose parameters are out of order no longer stops the conversion**: `\def\a#2{…}`, `#1#1`, `#a` or a
    tenth parameter is an Error, "Parameters must be numbered consecutively" or "You already have nine parameters", and
    the definition is the one TeX makes (the digit TeX expected, the token read again), instead of a Fatal that lost the
    document (shared with Perl, KNOWN_PERL_ERRORS #1462; TeX's own recovery, as BM Q&A Q4.3 asks). LaTeX's `\in@` is the kernel's since 2011, so searching for a
    text holding a `#` no longer makes an invalid definition (KNOWN_PERL_ERRORS #1463). Guards
    `perfect_kernel_batchfatalsoft::{def_parameters_are_numbered_as_tex_numbers_them, in_at_reads_one_parameter_after_the_searched_text}`.
  - **`\newcommandx[1 ]` no longer stops the conversion**: xargs's argument count is read as TeX reads a number, so a
    space after it is no Fatal (`ParseIntError`), and a count out of 0..9 is xargs's or LaTeX's Error; a default for an
    argument above the count (a label is a digit `1`…`9`) is xargs's "Illegal argument label" Error, the default
    ignored. Guard `perfect_kernel_batchfatalsoft::xargs_count_is_read_as_a_tex_number`.
  - **A `#` made by `\let` in a parameter text counts as a `#`**: `\let\P=# \def\q\P\P1{…}` is TeX's two parameters
    and an Error each, where the two were halved into one silent `#1`. Guard
    `perfect_kernel_batchfatalsoft::def_parameters_are_numbered_as_tex_numbers_them`.
  - **`\fontfamily` keeps its family under the lltjfont hook** (luatex preload, jlreq/ctex): the hook's
    `\edef\f@family{##1}` made the family the literal `#1`, so `\fontfamily{cmtt}\selectfont` lost the typewriter font.
    Guard `perfect_kernel_batchfatalsoft::lltjfont_hook_fontfamily_keeps_its_family`.
