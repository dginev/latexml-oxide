## KPE-NEXT. footmisc: none of the package's switches is defined (`\ifFN@multiplefootnote`, …)

`LaTeXML/lib/LaTeXML/Package/footmisc.sty.ltxml:19-22` declares every option as a no-op and defines none of the ten
`\newif` switches of footmisc.sty:66-153, 189 (`\ifFN@robust`, `\ifFN@para`, `\ifFN@sidefn`, `\ifFN@perpage`,
`\ifFN@fixskip`, `\ifFN@abovefloats`, `\ifFN@hangfoot`, `\ifFN@stablefootnote`, `\ifFN@multiplefootnote`,
`\ifFN@setspace`). Trigger: `\usepackage{footmisc}\makeatletter\ifFN@multiplefootnote x\fi` (pdflatex: 0 errors;
undefined in Perl). LyX's preamble tests the switch around an unclosed `\renewcommand*\@footnotemark{`. Fixed in Rust:
`footmisc_sty.rs` defines them with footmisc's defaults and options (repros `package-bindings/footmisc_switches_*`).
