//! pict2e.sty — extended LaTeX picture environment.
//!
//! pict2e enhances the standard LaTeX picture environment with arbitrary-
//! slope `\line` / `\vector`, smooth curves, quadratic/cubic Bezier
//! handling and a PostScript-like path interface. LaTeX picture is rendered
//! as XML/SVG in our pipeline regardless of driver, so the driver-dispatch
//! chain (p2e-pdftex.def, p2e-dvips.def, …) has no XML meaning and is not
//! raw-loaded; the user-facing commands are bound here.
//!
//! Under `\pdfoutput=0` (pdftex.rs:11, and Perl) pict2e.cfg would pick the
//! dvips driver and pict2e.sty:160 `\ifnum\pIIe@mode>\z@` would define the
//! path interface `\moveto`/`\lineto`/`\curveto`/`\circlearc`/`\closepath`/
//! `\strokepath`/`\fillpath` (pict2e.sty:742-774). An earlier stub skipped
//! them ("No suitable driver" was a stale reading), so fancyqr-doc and
//! curve2e-manual (curve2e.sty:19 requires pict2e, :92 `\let\originalmoveto
//! \moveto`) failed on `undefined:\moveto` while same-host Perl (raw load)
//! converted with an empty picture. Here the path is accumulated per subpath
//! and stroked/filled as `ltx:line` polylines (curves and arcs sampled), which
//! renders what Perl drops. Witness 2503.14673 (pict2e error blocking 1 paper).
//!
//! pict2e before v0.4b (2020/09/30, "use of fewer system dimension registers", pict2e.dtx:3317-3318) allocated
//! `\@tempdimd`; TeX Live's own ellipse.sty:95 and longfbox.sty:107, which load pict2e, still use it, so TL 2025
//! pdflatex fails on both ("Undefined control sequence", 101 errors on a one-ellipse document; 0 with
//! `\newdimen\@tempdimd`). This binding allocates it when undefined, loads trig as pict2e.sty:123 does in its mode > 0
//! branch (`\CalculateSin`/`\UseCos`), and binds the graph-code layer ellipse.sty drives directly (pict2e.sty:164-217:
//! `\pIIe@add@nums`, `\pIIe@add@CP`, `\pIIe@addtoGraph` with the pdftex operator names) onto the native path, so an
//! ellipse's Bézier arcs are drawn; a path ended by `\pIIe@fillGraph` (`\fillpath`, `\ellipse*`, `\polygon*`) is one
//! filled, unstroked `ltx:line` (`\lx@pic@polyline`'s mode `2`, as `\circle*` fills). Perl reads pict2e raw. Witness
//! 2109.06028 (`\lfbox` around every hexdigest: run 349 Error with 643 errors, then Fatal at the same-error cap); run
//! 349 had 23 papers with undefined `\CalculateSin`/`\UseCos` and 18 with undefined `\pIIe@addtoGraph`. Guard
//! `perfect_kernel_batch67g::pict2e_ellipse_has_its_old_registers_and_trig`. (OD #590)
use crate::prelude::*;

/// The graph being built: what `\pIIe@GRAPH` holds. A global token register (pict2e.sty:186 `\global\pIIe@GRAPH`, :203
/// emptied by a stroke or a fill alone), so a path left unstroked is stroked with the next one, in another picture too, as
/// pdflatex prints it (`0 0 m 1 1 l 2 2 m 3 3 l S`), and it is state a rollback puts back: a rehearsal's path, stroked once
/// more at the body's `\strokepath`, gave one more line on and off alike.
#[derive(Clone, Default)]
struct Graph {
  /// One point list per subpath (`\moveto` opens one), in `\unitlength` multiples. `\strokepath`/`\fillpath` consume it.
  path:     Vec<Vec<(f64, f64)>>,
  /// The points `\pIIe@add@nums`/`\pIIe@add@CP` put on the graph ahead of the operator `\pIIe@addtoGraph` adds
  /// (pict2e.sty:206-217), in `\unitlength` multiples.
  operands: Vec<(f64, f64)>,
}

static GRAPH: DocumentState<Graph> = DocumentState::new("pict2e_graph");

/// `\unitlength` in sp, exact, as `{picture}`'s coordinates are scaled by it.
fn unitlength_sp() -> Result<i64> { latexml_engine::base_utilities::unitlength_sp() }

/// An angle argument (`\pIIe@arc … {start}{end}`): a plain or macro-held number.
fn pic_number(tokens: Tokens) -> Result<f64> {
  let text = Expand!(tokens).to_string();
  Ok(text.trim().parse().unwrap_or(0.0))
}

/// A driver-level `\pIIe@*` argument is a real dimension (pict2e.sty:267-308
/// `\pIIe@add@CP{#1}{#2}`): convert to `\unitlength` multiples.
fn pic_dim(d: Dimension) -> Result<f64> {
  let unit = unitlength_sp()?;
  Ok(if unit == 0 {
    0.0
  } else {
    d.value_of() as f64 / unit as f64
  })
}

fn path_push(point: (f64, f64), new_subpath: bool) {
  GRAPH.update(|graph| {
    let p = &mut graph.path;
    if new_subpath || p.is_empty() {
      p.push(Vec::new());
    }
    p.last_mut().expect("subpath").push(point);
  });
}

fn path_current() -> Option<(f64, f64)> {
  GRAPH.read(|graph| graph.path.last().and_then(|s| s.last().copied()))
}

/// Cubic Bezier from the current point, sampled into the current subpath.
fn path_curveto(c1: (f64, f64), c2: (f64, f64), end: (f64, f64)) {
  let (x0, y0) = path_current().unwrap_or((0.0, 0.0));
  for i in 1..=8 {
    let t = f64::from(i) / 8.0;
    let u = 1.0 - t;
    let x = u * u * u * x0 + 3.0 * u * u * t * c1.0 + 3.0 * u * t * t * c2.0 + t * t * t * end.0;
    let y = u * u * u * y0 + 3.0 * u * u * t * c1.1 + 3.0 * u * t * t * c2.1 + t * t * t * end.1;
    path_push((x, y), false);
  }
}

/// `\pIIe@arc[mode]{cx}{cy}{r}{start}{end}` (pict2e.sty:615-660): mode 0 = `\lineto` the arc's start from the
/// current point, 1 = `\moveto` it (a new subpath), 2 = the arc continues the current subpath (`\ifcase #1
/// \pIIe@lineto \or \pIIe@moveto \or \fi`, :643-646; the pict2e manual's `\circlearc[N]`). `\arc*`'s sector is the
/// mode 0 arc after a `\moveto` to the centre (:670-676). Angles in degrees, sampled every ≤10°.
fn path_arc(mode: i64, (cx, cy, r): (f64, f64, f64), start: f64, end: f64) {
  let sweep = end - start;
  let steps = ((sweep.abs() / 10.0).ceil() as usize).max(1);
  for i in 0..=steps {
    let a = (start + sweep * (i as f64) / (steps as f64)).to_radians();
    let point = (cx + r * a.cos(), cy + r * a.sin());
    if i == 0 && mode == 2 && path_current().is_some() {
      continue;
    }
    path_push(point, i == 0 && mode == 1);
  }
}

fn path_close() {
  GRAPH.update(|graph| {
    if let Some(sub) = graph.path.last_mut()
      && let Some(first) = sub.first().copied()
    {
      sub.push(first);
    }
  });
}

/// Emit one `\lx@pic@polyline{}{closed}(x,y)…` per subpath and clear the path. A closed polyline returns to its
/// start itself, so a subpath already closed by `\pIIe@closepath` (`\arc*`'s sector) drops its closing point.
fn path_flush(closed: &str) -> Result<Tokens> {
  let mut subpaths = GRAPH.update(|graph| std::mem::take(&mut graph.path));
  let mut out = Vec::new();
  if closed != "0" {
    for sub in &mut subpaths {
      if sub.len() > 2 && sub.first() == sub.last() {
        sub.pop();
      }
    }
  }
  for sub in subpaths.iter().filter(|s| s.len() > 1) {
    let mut pairs = String::new();
    for (x, y) in sub {
      pairs.push_str(&format!("({x},{y})"));
    }
    out.extend(
      Invocation!(T_CS!("\\lx@pic@polyline"), vec![
        Tokens!(),
        Tokens::new(ExplodeText!(closed))
      ])
      .unlist(),
    );
    out.extend(ExplodeText!(&pairs));
  }
  Ok(Tokens::new(out))
}

LoadDefinitions!({
  // pict2e.sty:123, the mode > 0 branch: trig.sty's `\CalculateSin`/`\UseCos` (ellipse.sty:121-124, :213-218;
  // longfbox.sty:105-107).
  RequirePackage!("trig");
  // pict2e before v0.4b (2020/09/30, "use of fewer system dimension registers", pict2e.dtx:3317-3318) allocated
  // `\@tempdimd`; ellipse.sty:95 and longfbox.sty:107 still use it, and TeX Live 2025 pdflatex fails on both without it
  // (2109.06028: 643 Errors, then the same-error cap's Fatal).
  RawTeX!(r"\ifx\undefined\@tempdimd \newdimen\@tempdimd \fi");
  def_macro_noop("\\OriginalPictureCmds")?;
  // Its `\line`, `\vector` and `\@circle` are all `\@wholewidth` wide (pict2e.sty:197, :450), until
  // `\OriginalPictureCmds` gives the kernel's back (:135-145); the option `original` leaves the kernel's (:60, :121).
  let options = lookup_vecdeque("opt@pict2e.sty").unwrap_or_default();
  if !options
    .iter()
    .any(|option| option.to_string() == "original")
  {
    RawTeX!(
      r"\let\lx@pictii@fontwidth\lx@pic@fontwidth \let\lx@pictii@slopewidth\lx@pic@slopewidth
\def\lx@pic@fontwidth{\@wholewidth}\let\lx@pic@slopewidth\lx@pic@fontwidth
\def\OriginalPictureCmds{\let\lx@pic@fontwidth\lx@pictii@fontwidth \let\lx@pic@slopewidth\lx@pictii@slopewidth}"
    );
  }
  // pict2e.sty:686-740 — the polygonal-line family that curve2e.sty:240
  // `\renewcommand*`s (sapthesis-doc, unifith-doc: `\polyline` undefined).
  // `\lx@pic@polyline{terminators}{closed}` (latex_constructs.rs) reads the
  // `(x,y)…` pairs and emits one `ltx:line`.
  DefMacro!("\\polyline []", "\\lx@pic@polyline{}{0}");
  DefMacro!("\\Line", "\\lx@pic@polyline{}{0}");
  // Each segment of a `\polyvector` is a vector with its own head (pict2e.sty:700-722).
  RawTeX!(
    r"\def\Vector(#1,#2)(#3,#4){\polyvector(#1,#2)(#3,#4)}
\def\polyvector(#1){\@ifnextchar({\@polyvector(#1)}{\PackageWarning{pict2e}%
{Polygonal vectors require at least two vertices!}\ignorespaces}}
\def\@polyvector(#1)(#2){\lx@pic@polyline{->}{0}(#1)(#2)\relax\@ifnextchar({\@polyvector(#2)}{\ignorespaces}}"
  );
  // `\polygon*` fills the polygon (pict2e.sty:731-740 `\pIIe@polygon` → `\fillpath`).
  DefMacro!("\\polygon OptionalMatch:*", sub[(star)] {
    TokenizeInternal!(if star.is_some() { "\\lx@pic@polyline{}{2}" } else { "\\lx@pic@polyline{}{1}" })
  });
  def_macro_noop("\\pIIe@vector@ltx")?;
  def_macro_noop("\\pIIe@vector@pst")?;

  // The driver level `\pIIe@moveto{dim}{dim}` … (pict2e.sty:267-308) feeds a
  // subpath accumulator; every argument is a real dimension read by the
  // engine (`{Dimension}`), so register and `\dimexpr` coordinates
  // (FramedSyntax.sty:189 `\moveto(\SIXR,\SIYD+#4)`) scale correctly — an
  // earlier string parse of the expansion read a register name as 0 (141
  // zero-point frames in curve2e-manual). Guards:
  // `perfect_kernel_batch56::{pict2e_path_interface_strokes_a_polyline,
  // curve2e_raw_load_renders_arcs_and_vectors}`.
  DefPrimitive!("\\pIIe@moveto {Dimension}{Dimension}", sub[(x, y)] {
    path_push((pic_dim(x)?, pic_dim(y)?), true);
    Ok(Vec::new())
  });
  DefPrimitive!("\\pIIe@lineto {Dimension}{Dimension}", sub[(x, y)] {
    path_push((pic_dim(x)?, pic_dim(y)?), false);
    Ok(Vec::new())
  });
  DefPrimitive!(
    "\\pIIe@curveto {Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}",
    sub[(x1, y1, x2, y2, x3, y3)] {
      let c1 = (pic_dim(x1)?, pic_dim(y1)?);
      let c2 = (pic_dim(x2)?, pic_dim(y2)?);
      let end = (pic_dim(x3)?, pic_dim(y3)?);
      path_curveto(c1, c2, end);
      Ok(Vec::new())
    }
  );
  DefPrimitive!("\\pIIe@arc [Number]{Dimension}{Dimension}{Dimension}{}{}", sub[(mode, cx, cy, r, start, end)] {
    let centre = (pic_dim(cx)?, pic_dim(cy)?, pic_dim(r)?);
    path_arc(mode.value_of(), centre, pic_number(start)?, pic_number(end)?);
    Ok(Vec::new())
  });
  DefPrimitive!("\\pIIe@closepath", sub[()] {
    path_close();
    Ok(Vec::new())
  });
  // The graph-code level a package may drive directly (ellipse.sty:222-245 `\pIIe@elliparc@draw`): operands, then
  // the operator that takes them (pict2e.sty:164-217, the pdftex names of the mode 2 branch).
  RawTeX!(
    r"\def\pIIe@moveto@op{m}\def\pIIe@lineto@op{l}\def\pIIe@curveto@op{c}\def\pIIe@closepath@op{h}
\def\pIIe@setlinewidth@op{w}\def\pIIe@stroke@op{S}\def\pIIe@fill@op{f}\def\pIIe@concat@op{cm}
\def\pIIe@CPx{}\def\pIIe@CPy{}
\def\pIIe@add@CP#1#2{\begingroup\@tempdima#1\xdef\pIIe@CPx{\the\@tempdima}\@tempdimb#2\xdef\pIIe@CPy{\the\@tempdimb}%
  \lx@pIIe@operand\@tempdima\@tempdimb\endgroup}
\def\pIIe@add@nums#1#2{\lx@pIIe@operand{#1}{#2}}"
  );
  DefPrimitive!("\\lx@pIIe@operand {Dimension}{Dimension}", sub[(x, y)] {
    let point = (pic_dim(x)?, pic_dim(y)?);
    GRAPH.update(|graph| graph.operands.push(point));
    Ok(Vec::new())
  });
  DefPrimitive!("\\pIIe@addtoGraph {}", sub[(op)] {
    let operands = GRAPH.update(|graph| std::mem::take(&mut graph.operands));
    match (Expand!(op).to_string().trim(), operands.as_slice()) {
      ("m" | "moveto", [.., point]) => path_push(*point, true),
      ("l" | "lineto", [.., point]) => path_push(*point, false),
      ("c" | "curveto", [.., c1, c2, end]) => path_curveto(*c1, *c2, *end),
      ("h" | "closepath", _) => path_close(),
      // A transformation or a drawing parameter: the picture's own XML carries neither.
      _ => {},
    }
    Ok(Vec::new())
  });
  DefMacro!("\\pIIe@strokeGraph", sub[()] { path_flush("0") });
  DefMacro!("\\pIIe@fillGraph", sub[()] { path_flush("2") });
  // The user level, verbatim pict2e.sty:742-774 (the mode > 0 branch a
  // driver enables): `\@defaultunitsset` scales a bare number by
  // `\unitlength` and passes a dimension through. Plain macros, so
  // curve2e.sty:92-96 can `\let\originalmoveto\moveto` and wrap them for its
  // macro-pair `(\P)` form; `\lx@pictii@*` are stable aliases of the same.
  RawTeX!(
    r"\ifx\undefined\pIIe@tempdima \newdimen\pIIe@tempdima \fi
\ifx\undefined\pIIe@tempdimb \newdimen\pIIe@tempdimb \fi
\ifx\undefined\pIIe@tempdimc \newdimen\pIIe@tempdimc \fi
\ifx\undefined\pIIe@tempdimd \newdimen\pIIe@tempdimd \fi
\ifx\undefined\pIIe@tempdime \newdimen\pIIe@tempdime \fi
\ifx\undefined\pIIe@tempdimf \newdimen\pIIe@tempdimf \fi
\def\moveto(#1,#2){\@killglue
  \@defaultunitsset\pIIe@tempdima{#1}\unitlength
  \@defaultunitsset\pIIe@tempdimb{#2}\unitlength
  \pIIe@moveto{\pIIe@tempdima}{\pIIe@tempdimb}\ignorespaces}
\def\lineto(#1,#2){\@killglue
  \@defaultunitsset\pIIe@tempdima{#1}\unitlength
  \@defaultunitsset\pIIe@tempdimb{#2}\unitlength
  \pIIe@lineto{\pIIe@tempdima}{\pIIe@tempdimb}\ignorespaces}
\def\curveto(#1,#2)(#3,#4)(#5,#6){\@killglue
  \@defaultunitsset\pIIe@tempdima{#1}\unitlength
  \@defaultunitsset\pIIe@tempdimb{#2}\unitlength
  \@defaultunitsset\pIIe@tempdimc{#3}\unitlength
  \@defaultunitsset\pIIe@tempdimd{#4}\unitlength
  \@defaultunitsset\pIIe@tempdime{#5}\unitlength
  \@defaultunitsset\pIIe@tempdimf{#6}\unitlength
  \pIIe@curveto{\pIIe@tempdima}{\pIIe@tempdimb}{\pIIe@tempdimc}{\pIIe@tempdimd}{\pIIe@tempdime}{\pIIe@tempdimf}\ignorespaces}
\newcommand*\circlearc[6][0]{\@killglue
  \@defaultunitsset\pIIe@tempdima{#2}\unitlength
  \@defaultunitsset\pIIe@tempdimb{#3}\unitlength
  \@defaultunitsset\pIIe@tempdimc{#4}\unitlength
  \pIIe@arc[#1]{\pIIe@tempdima}{\pIIe@tempdimb}{\pIIe@tempdimc}{#5}{#6}\ignorespaces}
\def\closepath{\pIIe@closepath}
\def\strokepath{\pIIe@strokeGraph}
\def\fillpath{\pIIe@fillGraph}
\let\lx@pictii@moveto\moveto \let\lx@pictii@lineto\lineto \let\lx@pictii@curveto\curveto"
  );
  // pict2e.sty:667-684 `\arc[start,end]{radius}` (a stroked circular arc about the current `\put` point, by default
  // the whole circle) and `\arc*` (the filled sector), verbatim (68b, binding gaps G3; 1201.4907, 1503.03277,
  // 1503.03676, 1507.03747, 1611.00631, 2001.00020, 0811.3832).
  RawTeX!(
    r"\newcommand*\pIIearc{\@ifstar{\@tempswatrue\pIIe@arc@}{\@tempswafalse\pIIe@arc@}}
\newcommand*\pIIe@arc@[2][0,360]{\pIIe@arc@@(#1){#2}}
\def\pIIe@arc@@(#1,#2)#3{\@defaultunitsset\pIIe@tempdima{#3}\unitlength
  \if@tempswa\pIIe@moveto\z@\z@\pIIe@arc{\z@}{\z@}{\pIIe@tempdima}{#1}{#2}\pIIe@closepath\pIIe@fillGraph
  \else\pIIe@arc[1]{\z@}{\z@}{\pIIe@tempdima}{#1}{#2}\pIIe@strokeGraph\fi}
\let\arc\pIIearc"
  );
  // pict2e.sty:78-80 arrow-head parameters, :603 `\pIIe@bezier@QtoC`,
  // :779-791 the line cap/join declarations (pdfTeX driver operators).
  RawTeX!(
    r"\newcommand*\pIIe@FAL{1.52}\newcommand*\pIIe@FAW{3.2}\newcommand*\pIIe@CAW{1.5pt}
\newcommand*\pIIe@bezier@QtoC[3]{\@tempdimc#1\relax \advance\@tempdimc-#2\relax
  \divide\@tempdimc\thr@@ \advance\@tempdimc #2\relax #3\@tempdimc}
\ifx\undefined\@arclen \newdimen\@arclen \fi
\ifx\undefined\@arcrad \newdimen\@arcrad \fi
\newcommand*\pIIe@linecap@op{J}\newcommand*\pIIe@linejoin@op{j}
\def\pIIe@linecap{}\def\pIIe@linejoin{}
\def\buttcap{\edef\pIIe@linecap{ 0 \pIIe@linecap@op}}
\def\roundcap{\edef\pIIe@linecap{ 1 \pIIe@linecap@op}}
\def\squarecap{\edef\pIIe@linecap{ 2 \pIIe@linecap@op}}
\def\miterjoin{\edef\pIIe@linejoin{ 0 \pIIe@linejoin@op}}
\def\roundjoin{\edef\pIIe@linejoin{ 1 \pIIe@linejoin@op}}
\def\beveljoin{\edef\pIIe@linejoin{ 2 \pIIe@linejoin@op}}
\def\pIIe@mode{2}"
  );
  // curve2e.sty:273-280 `\@picture` sets `\pict@dimen`/`\pict@offset` for its
  // grid defaults; the picture environment constructor (sect13.rs) records the
  // same pairs, so expose them here.
  DefMacro!(T_CS!("\\pict@dimen"), None, {
    ExplodeText!(
      &lookup_value("PICTURE_DIMEN")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "0,0".into())
    )
  });
  DefMacro!(T_CS!("\\pict@offset"), None, {
    ExplodeText!(
      &lookup_value("PICTURE_OFFSET")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "0,0".into())
    )
  });
  // pict2e.sty:791 `\cbezier[N](p0)(p1)(p2)(p3)` — the cubic Bézier pict2e adds
  // beside the kernel's `\qbezier` (halloweenmath-man draws its pumpkins with
  // it); forwarded to the kernel's four-point `\lx@pic@cbezier`. Its `\pIIe@@cbezier#1)#2(#3)#4(#5)#6(` (:794)
  // discards what stands between the pairs, as the kernel's `\bezier` does (`SkipToPair`).
  // Guards: `perfect_kernel_batch56::pict2e_cbezier_cubic`,
  // `perfect_kernel_batchqbeziersep::pict2e_cbezier_commas_between_pairs`.
  DefMacro!("\\cbezier [Number] Pair SkipToPair Pair SkipToPair Pair SkipToPair Pair", sub[args] {
    let get_pair = |i: usize| -> (f64, f64) {
      args.get(i).and_then(|a| match a {
        ArgWrap::Pair(p) => Some((p.x.0, p.y.0)),
        _ => None,
      }).unwrap_or((0.0_f64, 0.0_f64))
    };
    let n = args.first().map(|a| a.revert().unwrap_or_default()).unwrap_or_default();
    let mut result = Vec::with_capacity(50);
    result.push(T_CS!("\\lx@pic@cbezier"));
    result.push(T_BEGIN!());
    result.extend(n.unlist_ref().iter().copied());
    result.push(T_END!());
    for i in 1..=4 {
      let (x, y) = get_pair(i);
      result.push(T_BEGIN!());
      result.extend(Explode!(s!("{}", x)));
      result.push(T_END!());
      result.push(T_BEGIN!());
      result.extend(Explode!(s!("{}", y)));
      result.push(T_END!());
    }
    Ok(Tokens::new(result))
  });
});
