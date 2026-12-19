## Closes

  - EXTRABRACE M3 (RC_EXTRABRACE_2026-12-19): titlesec's `\ttlf@<sec>` record was never defined, so a document's
    `\@secondofsix\ttlf@section` read met `\relax` (2605.12333, 2606.11041: 2 Errors → 0 each); KPE 1495; guards
    `perfect_kernel_batchebtitlesec::titlesec_record_is_read_as_data`, `titlesec_record_is_kept_as_titlesec_keeps_it`.

## Rows

v0.8.2:

  - TTLFSTYLE — [binding] titlesec's load-time `\ttlf@<sec>` has an empty style where the class's `\@startsection`
    call is not ours to read (the kernel's `\section` carries none): pdflatex's `\normalfont\Large\bfseries`
    (article), `\normalfont\small\bfseries` (revtex4-2.cls:6628-6670); a read-back format loses the class font; 1
  - TTLFOPTS — [binding] titlesec's font options (`bf`, `sf`, `big`, `raggedright`, …; titlesec.sty:1579-1628
    `\ttl@fonts`/`\ttl@sizes`/`\ttl@fil`) are not read: neither the headings nor the `\ttlf@<sec>` record take them; 1
  - TTLSREC — [binding] `\titlespacing` is a no-op, so `\ttls@<sec>` (titlesec.sty:646-658) keeps the load-time
    fallback `{\z@}{\z@}{*3}{*2}{\z@}`; a document reading it back sees no change (none seen); 1
