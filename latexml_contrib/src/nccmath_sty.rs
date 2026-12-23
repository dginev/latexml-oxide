use latexml_package::prelude::*;

LoadDefinitions!({
  // nccmath.sty (ncctools), read as it is; amsmath's display internals are not ours, so what builds a display on them
  // goes to the kernel's: `\eqs[<skip>]{…}` and `\eqs*[<skip>]{…}` are eqnarray and eqnarray* as a command
  // (nccmath.sty:385-392, `\NCC@beqs`, whose `\column@plus` and `\make@display@tag` they reach; 1710.07165, 1803.11434).
  InputDefinitions!("nccmath", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  RawTeX!(
    r"\renewcommand{\eqs}{\@ifstar{\lx@nccmath@eqs{eqnarray*}}{\lx@nccmath@eqs{eqnarray}}}
\newcommand*{\lx@nccmath@eqs}[1]{\@ifnextchar[{\lx@nccmath@eqs@{#1}}{\lx@nccmath@eqs@{#1}[]}}
\long\def\lx@nccmath@eqs@#1[#2]#3{\begin{#1}#3\end{#1}\ignorespaces}"
  );
});
