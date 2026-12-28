## Closes

  - MTEXTIDDROP (`latexml_post/src/scan.rs` now scans `ltx:XMText[*]` inside `ltx:Math` so labelled targets inside
    `\parbox`/`\mbox` in math register in `ObjectDB` without scanning pure-math `XM*` nodes;
    `latexml_post/src/mathml/mod.rs` clones raw `ltx:` subtrees in `pmml_text_aux` via `clone_text_subtree_nested` —
    Perl `Post/MathML.pm:1073` + `Post.pm:1256-1281` `cloneNode($node, 'nest')` — uniquifying `xml:id` with suffix
    `nest` via `PostDocument::uniquify_id_ref`, remapping `fragid` and internal `idref`, stripping `labels`, and
    preserving `ltx:anchor` ids for `MATHANCHOR`)
