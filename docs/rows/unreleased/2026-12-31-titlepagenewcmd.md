## Rows

v0.8.2:

  - TITLEPAGEIFUNDEFINED — [frontmatter] a class's `\maketitle` that tests the name before defining it,
    `\@ifundefined{@maketitle}{\newcommand\@maketitle{…}}{}\@maketitle` over `report`: pdflatex prints the page (no
    `\@maketitle` there); ours has the name defined (our own, and the title-page runs' stand-ins), skips the
    definition and loses the page with `Warning:frontmatter:unclaimed_store` (0.8.0 kept it: its replay relaxed the
    name). `\ifx\@maketitle\@undefined` and `\ifdefined` read the same. No paper seen; 1
  - TITLEPAGENEWCMDTWICE — [diagnostics] a second `\maketitle` whose body `\newcommand`s `\@maketitle` again: pdflatex 1
    `!` ("already defined") and both pages printed; ours 0 Errors (the replay's group ends the definition), and a
    labelled store's line ("Dissertation Committee: …") is printed by the first page only, as with `\def\@maketitle`
    (before this change too). No paper seen; 1

## Notes

- First bad merge: pull request 1611 (the title-page reading's wrapper and `\lx@title@block` made the name defined
  where 0.8.0's replay relaxed it). `title_block_newcommand_at_class_level` was lost on 0.8.0 too.
- Under a class whose base defines `\@maketitle` (article without its title page, amsart, memoir, scrreprt,
  elsarticle) pdflatex errs "already defined" and prints the base's page; ours refuses with Perl's Info and counts the
  class's stored words by `Warning:frontmatter:unclaimed_store`, as before (0.8.0 printed the class's page there).
- 1705.09269 (osudissert96) is unchanged: 8 Errors (`\E`, `\abs`, `\dotsb` undefined), 1,418 words, on both builds;
  its log has no `Ignoring redefinition (\newcommand)` Info for `\@maketitle`. Not root-caused here.

## Closes

- TITLEPAGENEWCMD — `\new@command` and `\provide@command` (`sect08.rs`) take a `\@maketitle` LaTeX does not have
  (`title_page_reading::no_title_block_here`, OD 1631): a class's `\maketitle` that `\newcommand`s its own
  `\@maketitle` over `report`, `book` or `article[titlepage]` keeps its title page. Witnesses 1608.01385,
  hep-lat0212009, 0906.0964, 0912.2937, 1308.2182, 1502.00578, 1608.08618, 2108.00330, 2112.02992, 2508.19274,
  2603.20906 (each gains 47 to 58 words). Guards: the rows of `sectioning-frontmatter/title_block_newcommand_in_class_maketitle`,
  `title_block_providecommand_in_class_maketitle`, `title_block_newcommand_after_latex_maketitle`,
  `title_block_newcommand_of_a_let_copy`, and the controls `title_block_page_in_class_maketitle_body_CONTROL`,
  `title_block_def_in_class_maketitle_CONTROL`, `title_block_newcommand_under_article_refused_CONTROL`.
- TITLEPAGENEWCMDLOAD — the same admit as the class loads (`\newcommand\@maketitle` at class level over `report`):
  row `sectioning-frontmatter/title_block_newcommand_at_class_level` (lost on 0.8.0 too).
