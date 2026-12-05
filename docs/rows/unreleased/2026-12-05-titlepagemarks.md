## Rows

- v0.8.2:
  - TITLINGFNMARK — titling on a title page under an emptied `\@makefnmark`: titling's `\maketitle` sets its own
    `\@makefnmark` (titling.sty:122-123), so pdflatex prints "Ann Able1 Bob Baker2"; we write both notes unmarked (the
    fail-safe, `enter_title_page_marks` declares no hook): `\documentclass{report}\usepackage{titling}
    \makeatletter\renewcommand\@makefnmark{}\makeatother` + two `\thanks`; 1
  - SIAMPROCTP — siamproceedings' `titlepage` `\maketitle` (siamproceedings.sty:153-176) prints the arabic in force
    ("Ann Able1 Bob Baker2"); its binding declares no marks, so both notes are unmarked. RED
    `mtreduceb_siamproceedings_titlepage_marks_unknown` (was under TITLEPAGEMARKS); 1
  - TPTHANKSBODY — a `\thanks` outside `\maketitle` (a `{titlepage}` environment of its own, report): pdflatex prints
    its mark "Ann Able1", steps the counter (the body's first note 2) and never prints its text; we keep the text as
    an unmarked pubnote and step nothing (the body's note 1). Pre-existing:
    `\begin{titlepage}Ann Able\thanks{Ann note.}\end{titlepage} Body\footnote{Body note.}`; 1
  - TITLINGCONT — titling's `\continuousmarks` (titling.sty:63-64, :140 `\@bscontmark`) is a no-op in its binding and
    the kernel's reset after the title always runs: report + titling + `\continuousmarks` + two `\thanks`, pdflatex
    numbers the body's first note 3, we number it 1 (the title marks 1 2 right). Pre-existing; 1
  - FNMARKNAME — a title page's `\@makefnmark` is read for the name `\@thefnmark` (`reaches_the_fnmark`,
    `latex_constructs/mod.rs`), not for a print: a chain that only tests it (`\def\mycheck{\ifx\@thefnmark\@empty\fi}`)
    or prints it under a false switch (`\ifshowmarks…\@thefnmark\fi`) is marked 1 2 where pdflatex prints no mark
    (the top-level `\ifshowmarks` case since the title-page read began). `read_marks_part`'s `prints_the_mark` has the
    same blindness and does not walk a `\renewcommand\@makefnmark{\mymark}` body. No TL class or witness shows it; 1

## Closes

- TITLEPAGEMARKS
