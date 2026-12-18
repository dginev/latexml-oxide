  - **A loop that a package catches still stops the conversion**: when an expansion or digestion inside a package
    binding hits a resource limit (the pushback, token, conditional or loop limit, the memory budget or the deadline)
    and the binding goes on, the reading stops at the next step, as Perl's `Fatal` stops it inside an `eval`. siunitx's
    `\DeclareSIUnit` with a looping unit body, `\color[model]`, listings' `backgroundcolor` and a Rhai script's
    `try`/`catch` read on past the loop and wrote the rest of the document with every later Error muted; they now end as
    an uncaught loop does: one Fatal, the "not recovering" Warning, status 3; a `--streaming` conversion too, where
    the loop is caught just before a fragment ends or in the document's last step. Guards
    `perfect_kernel_batchfatalbackstop::{a_caught_resource_fatal_stops_the_reading,
    a_caught_resource_fatal_stops_a_streamed_reading, a_probe_runs_caught_resource_fatal_is_its_own}`.
  - **A loop in a class's title page that only LaTeXML runs no longer stops the conversion**: the runs that print what a
    class's own `\maketitle`, `\@maketitle`, refused `\author` or `{titlepage}` `\title` would print, which LaTeXML
    makes with the title fields already in the frontmatter, drop a loop raised in them, caught by a package or not, as
    the title-page check already did; the document converts whole. And a caught loop ends the box, list or package
    being read at once, rather than running every later loop in it first. Guards
    `perfect_kernel_batchfatalbackstop::{a_title_page_runs_runaway_is_its_own, a_caught_resource_fatal_ends_what_is_read}`.
