## Rows

v0.8.2:

  - TITLEPAGEIFUNDEFINED — [frontmatter] two tests of the name still find our `\@maketitle` under `report`, where LaTeX
    has none, and the class's page is lost (0.8.0 lost both too): `\ifx\@maketitle\@undefined` or `\ifdefined` in the
    class's `\maketitle` (the replay makes the name `\relax`, not undefined: `title_page_replay_tokens`, sect05.rs), and
    `\@ifundefined{@maketitle}` as the class loads (the kernel's predefinition stands). No paper seen; 1
  - TITLEPAGENEWCMDTWICE — [frontmatter] a `\maketitle` run twice whose body `\newcommand`s `\@maketitle` in a group:
    pdflatex prints both pages whole; ours prints a labelled store's line ("Dissertation Committee: …") for the first
    only, as with `\def\@maketitle` (0.8.0 too, for `\def`). No paper seen; 1

## Notes

- First bad merge: pull request 1611 (the title-page reading's wrapper and `\lx@title@block` made the name defined
  where 0.8.0's replay relaxed it). `title_block_newcommand_at_class_level` was lost on 0.8.0 too.
- Under a class whose base defines `\@maketitle` (article without its title page, amsart, memoir, scrreprt,
  elsarticle) pdflatex errs "already defined" and prints the base's page; ours refuses with Perl's Info and counts the
  class's stored words by `Warning:frontmatter:unclaimed_store`, as before (0.8.0 printed the class's page there).

## Closes

- TITLEPAGENEWCMD — `\new@command` and `\provide@command` (`sect08.rs`) take a `\@maketitle` LaTeX does not have
  (`title_page_reading::no_title_block_here`, OD 1631), and the title-page reading leaves the name free there: a class's
  `\maketitle` that defines its own `\@maketitle` over `report`, `book` or `article[titlepage]` keeps its title page.
  Witnesses 1608.01385, hep-lat0212009, 0906.0964, 0912.2937, 1308.2182, 1502.00578, 1608.08618, 1705.09269,
  2108.00330, 2112.02992, 2508.19274, 2603.20906 (each gains 47 to 58 words). Guards: the rows of
  `sectioning-frontmatter/title_block_newcommand_in_class_maketitle`, `title_block_providecommand_in_class_maketitle`,
  `title_block_newcommand_after_latex_maketitle`, `title_block_newcommand_of_a_let_copy`,
  `title_block_tested_undefined_in_class_maketitle`, and the controls `title_block_page_in_class_maketitle_body_CONTROL`,
  `title_block_def_in_class_maketitle_CONTROL`, `title_block_newcommand_under_article_refused_CONTROL`.
- TITLEPAGENEWCMDLOAD — the same admit as the class loads (`\newcommand\@maketitle` at class level over `report`):
  row `sectioning-frontmatter/title_block_newcommand_at_class_level` (lost on 0.8.0 too).
