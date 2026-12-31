## Rows

v0.8.1:

  - PSTNODEBAREINPUT — an extension-less `\input pst-node` met while definitions are read takes the raw file past our
    binding, and the later `\usepackage{pst-node}` loads nothing: `\@ifpackageloaded{pst-node}` is false where latex says
    true, `\lx@pst@fnode` is undefined and an `\ncput` label has the raw zero-width form, with no Error (0.8.0 alike).
    Eleven TeX Live generic files input it so (pst-solides3d, pst-mirror, pst-rputover, pst-jtree, pst-cie, pstricks-add,
    pst-bspline, pst-bezier, pndraw, pst-magneticfield, pst-solarsystem); Perl tries `<name>.tex` first for a type-less
    request (Package.pm:2096-2097). Suspected site: `content.rs` `input()`, the plain content branch, which hands
    `input_definitions` the bare name. Minimal: `\usepackage{pst-solides3d}\usepackage{pst-node}` against
    `\usepackage{pst-node}` alone (the plan's `d13_solides_then_node`, `d13c_node_only_CONTROL`); S

v0.8.2:

  - INPUTINGROUP — a bound file first `\input` inside a group in a package: `\begingroup\input pst-node.tex \endgroup`
    then `\usepackage{pst-node}` (or a second `\input pst-node.tex`) and `\fnode`, `\cnode`, `\ncline`. latex 0 `!` (the
    file's own guard is local, so TeX reads it again after the group); ours 3 Errors `undefined`, before PSTNODETWICE
    too: our loaded flag is global while the raw definitions are local. No paper known; S
  - RELOADABLEONCE — a binding whose inner raw read is reloadable (pgfkeys.code.tex, pgfmath.code.tex) reads its raw file
    once since PSTNODETWICE where TeX reads it at every `\input` from a package: a document's OWN file of that name that
    counts its reads prints 1 where latex prints 2. TeX Live's real files give byte-identical output. No paper known; S
  - OWNBOUNDNAME — a document's own `epsf.tex`, `pst-node.tex` or `harvmac.tex` holding text, `\input` in the body, is
    never read: the binding answers for the name, where latex prints the file each time (Perl alike; before
    PSTNODETWICE too). From a package an own `mssymb.tex` or `xypic.tex` is likewise never read. No paper known; S
  - TFFRAME — `\pstree{\Tf}{…}`: the root's frame is not drawn (the node is an empty zero-width text); the tree's other
    nodes and lines are. The row `pstnode_input_twice_tree_tf` pins today's form; S

## Notes

- A binding that must run at every `\input` says so with `<file>_unmarks_itself` (pgfutil-common.tex, witness
  2102.05545): the once-only rule of PSTNODETWICE leaves it reloading (two `(Loading pgfutil-common.tex` after a
  package's own `\input pgfutil-common.tex`).
- `\input xylatexml.tex`, `\input diagrams.tex` (no such file in TeX Live) and `\input tcblistingscore.code.tex` (48 `!`
  in latex) twice from a package are not valid TeX input; ours 0 Errors, one binding run each since PSTNODETWICE.

## Closes

- PSTNODETWICE — a binding runs once per document, however often its file is `\input`; only a raw file is read again
  (Perl `loadLTXML`, Package.pm:2326-2328). `content.rs` `input()` asked for a reload of every `.tex` met while
  definitions are read, so pst-coil.tex's, pst-tree.tex's or pstricks-add.tex's `\input pst-node.tex` ran
  `pst_node_tex.rs` a second time, which saved its own `\fnode@ii` wrapper: "Infinite digestion loop" at the first
  `\fnode`, `\psfblock`, `\psusampler` or `\Tf`. Witnesses 1211.4706, 1212.1021, 1302.5734, 1608.04872. Guards: the rows
  of `graphics-tikz/pstnode_input_twice_*`, `perfect_kernel_batch54::bound_tex_reinput_during_definitions_runs_its_binding_once`.
