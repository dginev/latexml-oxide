\NeedsTeXFormat{LaTeX2e}\ProvidesClass{lxnamedload}[2026/12/31 a load command only named]
\iffalse \LoadClass{\lx@nobase}\fi
\LoadClass{article}
\def\lx@twice{\ClassError{lxnamedload}{do not \LoadClass twice}{Use \string\LoadClass\space once.}}
\typeout{lxnamedload: \string\LoadClass, then \meaning\LoadClassWithOptions}
