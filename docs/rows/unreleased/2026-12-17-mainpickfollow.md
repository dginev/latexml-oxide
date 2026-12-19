## Rows

MAINPICKFOLLOW's residuals: engine gaps its probes met once the main-file follower picks the file pdflatex compiles.

LONG_TAIL:

  - INCLUDEPREAMBLE — [engine] `\include{f}` before `\begin{document}` reads `f` as `\input` does (latex.ltx
    `\@include`'s `\@nodocument` branch, `\@input@{#1}`: `\include{body.inc}` opens `body.inc`, pdflatex 0 `!`); ours
    asks for `body.inc.tex` ("No file body.inc.tex.", Fatal `Document:Malformed` when that file holds the
    `\begin{document}`); `sect11.rs` `\include{}`; synthetic; 0
  - INPUTQUOTED — [engine] the primitive form `\input "my body" ` reads `my body.tex` in pdflatex (TeX Live's quoted
    file names); ours reads the name `my` (`Error:missing_file:my`); the braced `\input{"my body"}` reads
    it; synthetic; 0
  - INPUTBLANKGROUP — [engine] PARITY (KNOWN_PERL_ERRORS #1468): `\input{ {body}}` and `\InputIfFileExists{ {body}}`
    open `body.tex` in pdflatex (`\@firstofone` skips the blank before the group, tex.web §393); ours and Perl look up
    ` {body}`, `Error:missing_file`; the main-file follower reads it as pdflatex does, so a preamble beside a template
    that inputs its body so is now converted and fails (Fatal `Document:Malformed`) where the template was converted
    cleanly; `gullet.rs` `expand_as_file_name`; repro `loader/braced_file_name_after_a_blank`; synthetic; 0
  - FOLLOWINFOPATH — [io] on an archive input the follower's cap `Info:archive:input` names the candidate by its
    temporary unpack path (`/tmp/.tmpX/main.tex`), not its name in the archive; synthetic; 0
  - FOLLOWBUDGET — [perf] the follower's caps hold per candidate, not per detection: 40 tied candidates that each read
    one shared file of 65,000 names take ≈ 51 G instructions:u (≈ 20-30 s), linear in the candidates, so about 360
    reach the 180 s timeout; a per-detection cache of each file's names or a total budget closes it; synthetic; 0
  - FOLLOWIMPORTDIR — [io] the follower's visited set keys a file by its canonical path alone, so a file read in under
    two import folders (`\import{sub/}{x}` then `\input{sub/x}`, `x.tex` holding `\input{y}`: pdflatex opens `sub/y` and
    `./y`) resolves its names under the first folder only, unless met again shallower; a key of path plus canonical
    folder fixes it (keep the `\subimport{dNN/../}{x}` guard at `read: 2`); synthetic; 0
  - FOLLOWDEEPNAMES — [io] names collected at the follower's last depth count toward its 65,536-name cap though they
    are not followed: a preamble whose input four deep holds 70,000 `\input` lines (even under `\iffalse`) stays a
    candidate and, by its common name, beats a template; count them only when a re-visit follows them; synthetic; 0
  - ROUTEFOLLOW — [io] `converter.rs` `compile_route` and the figure-route follower resolve an `\input` name by their
    own rule (`name.tex`, then `name`, from the main's folder; quotes kept), not `main_tex.rs` `tex_input`'s pdflatex
    rule: `\input{"my preamble"}` or `\input{pre.sty}` beside a `pre.sty.tex` reads another file than pdflatex for the
    plain-vs-LaTeX and DVI tests; synthetic; 0

## Closes

- MAINPICKFOLLOW (the main-file follower after OD #1306: names resolved as pdflatex opens them — kpathsea's `tex`
  suffixes, quotes and blanks, `\InputIfFileExists`, `\@input`, `\include`'s `.tex`; each file read once by its
  canonical path, its inputs followed from the shallowest depth it is met, at most 256 distinct files and 65,536 names
  per candidate, a repeated name looked up once, with an `Info:archive:input` where a cap leaves a candidate
  undecided; the RSS guard skips visibly without `/proc`; `appears_binary`'s doc no longer claims to be Perl's `-B`;
  guards `main_tex::tests::{a_preamble_with_its_own_documentclass_is_not_the_main,
  the_follower_reads_each_file_once_and_at_most_its_cap, the_follower_looks_each_name_up_once_and_at_most_its_cap}`,
  `archive_tests::the_worker_picks_the_main_file_by_the_shared_chooser`,
  `perfect_kernel_batchmainpickfollow::{batchmainpickfollow_a_directory_input_logs_the_follower_cap,
  batchmainpickfollow_a_main_decided_past_the_name_cap_logs_no_info}`)
