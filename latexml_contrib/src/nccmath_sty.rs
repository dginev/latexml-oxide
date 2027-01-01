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
  // Its eqnarray ends a row with amsmath's `\\` (nccmath.sty:393-395; amsmath.sty:1174-1183): the kernel's (sect07.rs; keep
  // in step) but for the space it skips, so `\\ [\Theta]` starts a row (2508.19732). Never by `\new@ifnextchar`: its look
  // at the `&` of `\\&` ends the cell before the row does (tex.web §342; 1710.07165, 2506.03860).
  RawTeX!(r"\def\lx@eqnarray@newline{\lx@eqnarray@number@check\lx@alignment@newline@noskip}");
});
