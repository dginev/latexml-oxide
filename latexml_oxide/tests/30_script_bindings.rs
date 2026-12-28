//! End-to-end validation of runtime Rhai script bindings through a real
//! conversion (docs/parity/script_bindings_plan.md, milestone M4).
//!
//! A sample binding (one `DefMacro`, one `DefConstructor`) is authored in Rhai
//! and loaded at runtime via the *extra* binding dispatcher when the document
//! `\usepackage{lxrhaitest}`s it — exactly the path real contrib packages use.
//! We then assert on the produced XML: the macro must expand and the constructor
//! must emit its element.
#![cfg(feature = "runtime-bindings")]

use std::rc::Rc;

use latexml::core_interface::DigestionAPI;
use latexml_core::{Core, CoreOptions, common::error::Result, state};

/// A sample contrib binding, authored in Rhai (no Rust toolchain, no recompile).
const SAMPLE: &str = r##"
  // Expandable macro: \twicex{X} -> XX
  DefMacro("\\twicex{}", |gullet, x| Tokens(x, x));

  // Constructor (imperative, proxy syntax close to Perl's $document->method):
  // \myemph{X} -> <ltx:emph>X</ltx:emph>. `x` is a digested `{}` arg — an opaque
  // Digested handle the body hands to `document.absorb`.
  DefConstructor("\\myemph{}", |document, x| {
    document.openElement("ltx:emph");
    document.absorb(x);
    document.closeElement("ltx:emph");
  });

  // Undigested parameter (#634): Perl hands an `Undigested` arg to a CODE
  // replacement as raw *Tokens* (Constructor.pm:137 `$whatsit->getArgs`), never a
  // digested box — the reader keeps it undigested. So a Rhai imperative body must
  // receive `Tokens` (usable with UnTeX/Expand/absorb), NOT an opaque `Digested`
  // handle. \uarg{hi} -> <ltx:text class="uarg">U[hi]</ltx:text>. `UnTeX` is
  // registered ONLY for `Tokens`; before the fix `toks` arrived as a `Digested`
  // and this threw, degrading the binding (the reported "value of type Digested").
  DefConstructor("\\uarg Undigested", |document, toks| {
    let s = "U[" + UnTeX(toks) + "]";
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "uarg");
    document.absorbString(s);
    document.closeElement("ltx:text");
  });

  // Undigested arg absorbed directly: the dominant Perl port idiom
  // `$document->absorb($tokens)`. Guards the `absorb(Tokens)` overload (#634) —
  // \uabs{ZZ} -> <ltx:text class="uabs">ZZ</ltx:text>.
  DefConstructor("\\uabs Undigested", |document, toks| {
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "uabs");
    document.absorb(toks);
    document.closeElement("ltx:text");
  });

  // The documentation example, translated 1:1 from Perl. A no-arg constructor
  // that just (maybe-)closes elements; safe no-op where they aren't open.
  DefConstructor("\\endreferences", |document| {
    document.maybeCloseElement("ltx:biblist");
    document.maybeCloseElement("ltx:bibliography");
  });

  // Constructor (template form, the dominant dialect): \mytext{X} ->
  // <ltx:text class="rhai">X</ltx:text>, executed by the runtime template
  // interpreter (no Rhai per invocation).
  DefConstructor("\\mytext{}", "<ltx:text class=\"rhai\">#1</ltx:text>");

  // Re-entrancy: \wrap absorbs its (already-digested) argument, so
  // \wrap{\myemph{..}} makes one script constructor's body trigger another
  // script constructor's construction while \wrap's active-context is live.
  DefConstructor("\\wrap{}", |document, x| {
    document.openElement("ltx:text");
    document.absorb(x);
    document.closeElement("ltx:text");
  });

  // Imperative constructor exercising attributes + literal text:
  // \note{N} -> <ltx:text class="note">[N]</ltx:text>
  DefConstructor("\\note{}", |document, x| {
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "note");
    document.absorbString("[");
    document.absorb(x);
    document.absorbString("]");
    document.closeElement("ltx:text");
  });

  // Variable argument order + omission: 3 required args, template uses #3 then
  // #1 (reordered) and never references #2 (omitted) — exactly as the Rust
  // DefConstructor! macro / Perl template would.
  DefConstructor("\\rot{}{}{}", "<ltx:text>#3#1</ltx:text>");

  // Primitive: digestion-time side-effect into State (global, so it survives the
  // document group for the post-conversion assertion).
  DefPrimitive("\\setx{}", |stomach, v| { AssignValue("script:x", v, "global"); });

  // Corpus-shaped template constructor exercising a top-level CONDITIONAL with
  // `#n` rendering through the real Document pipeline (the #171 template AST):
  // \cif{X} -> <ltx:emph>X</ltx:emph> when the arg is truthy, else the else-branch.
  DefConstructor("\\cif{}", "?#1(<ltx:emph>#1</ltx:emph>)(<ltx:text class=\"empty\">none</ltx:text>)");

  // A 1:1 port of plain TeX's \footnote constructor (plain_constructs.rs L292,
  // Perl TeX.pool `\footnote`) — the richest real template in the corpus: `^`
  // float prefix, conditional attribute pair on a `#mark` property hole,
  // conditional `#prenote` content hole, plus mode + an afterDigest hook that
  // routes the digested mark arg into the property the template consumes.
  DefConstructor("\\fnote{}{}",
    "^<ltx:note role=\"footnote\" ?#mark(mark=\"#mark\")()>?#prenote(#prenote )()#2</ltx:note>", #{
    mode: "internal_vertical",
    beforeDigest: || neutralize_font(),
    afterDigest: |stomach, whatsit| {
      let m = ToString(whatsit.getArg(1));
      if m != "" { whatsit.setProperty("mark", m); }
    }
  });

  // `properties` as a CLOSURE (Perl `properties => sub {…}`): computes the
  // whatsit's property map from the digested args; the template reads it
  // through a `#cls` hole at attribute position.
  DefConstructor("\\pnote{}", "<ltx:text class=\"#cls\">#1</ltx:text>", #{
    properties: |stomach, x| #{ cls: "from-" + ToString(x) }
  });

  // `properties` as a STATIC MAP (Perl `properties => { key => value }`).
  DefConstructor("\\snote{}", "<ltx:text class=\"#cls\">#1</ltx:text>", #{
    properties: #{ cls: "static-props" }
  });

  // #635: READ a whatsit property inside an imperative constructor body. Perl
  // passes `$whatsit->getProperties` to the CODE replacement after the arguments
  // (Constructor.pm:137); the Rhai body receives them as one trailing map (#716).
  // \gp{Z} sets `tag`/`n` via its properties closure, then the body reads them
  // back: \gp{Z} -> <ltx:text class="gp">T-Z/2</ltx:text>.
  DefConstructor("\\gp{}", |document, x, all| {
    let t = all.tag;
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "gp");
    document.absorbString(t + "/" + all.n);
    document.closeElement("ltx:text");
  }, #{
    properties: |stomach, x| #{ tag: "T-" + ToString(x), n: "2" }
  });

  // Processing-instruction template (the class/package PI dialect shape).
  DefConstructor("\\mypi{}", "<?mypi data=\"#1\"?>");

  // The imperative `document.insertPI` method (#537), vs \mypi's template form.
  // Exercises both overloads: bare target, and target + attribute map.
  DefConstructor("\\rhpi", |document| {
    document.insertPI("rhpibare");
    document.insertPI("rhpi", #{ data: "imperative" });
  });

  // Environment, template form — a 1:1 port of latex_base's {quote}
  // (latex_constructs.rs L5019): the template's #body hole receives the
  // digested environment body.
  DefEnvironment("{rquote}", "<ltx:quote class=\"rhai\">#body</ltx:quote>", #{
    mode: "internal_vertical"
  });

  // Environment with a required argument — a 1:1 port of the cas-dc contrib
  // class's {bio}{} (cas_dc_cls.rs L108): #1 at attribute position + #body.
  // NB: an environment's `#n` at ATTRIBUTE position renders EMPTY — verified
  // identical in Perl LaTeXML, Rust native, and this runtime path (all three
  // emit <note role="biography"> with no name=). That's faithful semantics,
  // not a bug; the working idiom is `properties` (next specimen).
  DefEnvironment("{bio}{}",
    "<ltx:note role=\"biography\" name=\"#1\">#body</ltx:note>", #{
    mode: "internal_vertical"
  });

  // The Perl-idiomatic way to get an environment argument into an attribute:
  // route it through `properties` and use a `#prop` hole. (The attribute must
  // be schema-allowed: ltx:note has no @name, and BOTH Perl and Rust silently
  // drop schema-disallowed attributes — verified identical with a literal
  // name='LIT' probe. `class` is universally allowed.)
  DefEnvironment("{biop}{}",
    "<ltx:note role=\"biography\" class=\"#pname\">#body</ltx:note>", #{
    properties: |stomach, a| #{ pname: a }
  });

  // Environment, IMPERATIVE form — the {center}-style native shape
  // (sub[document, _args, props]): the body reaches #body through
  // document.absorbProperty.
  DefEnvironment("{rbox}", |document| {
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "rbox");
    document.absorbProperty("body");
    document.closeElement("ltx:text");
  });

  // #653: a VERBATIM environment body via StartSemiverbatim/EndSemiverbatim
  // (Perl `Package.pm` exports). The default neutralizes `^ _ ~ & $ # '` to
  // literal `OTHER`, so `2^3`/`a_b` in the body are text, not math sub/superscript
  // errors — while `\ { }` stay special so `\end{rvverb}` still parses. End at
  // `beforeDigestEnd` (the `\end`'s before-digest, before the environment's group
  // pop) so the pushed catcode frame is popped exactly once.
  DefEnvironment("{rvverb}", "<ltx:block class=\"rvverb\">#body</ltx:block>", #{
    beforeDigest: || StartSemiverbatim(),
    beforeDigestEnd: || EndSemiverbatim()
  });

  // ── Wave C/E: package-option machinery through a real \usepackage[draft] ──
  // (ieeetran/article classes' DeclareOption + ProcessOptions shape.)
  DeclareOption("draft", || AssignValue("rh:opt", "draft-on", "global"));
  ProcessOptions();

  // ieeetran {IEEEproof}-style: the `properties` closure DIGESTS content
  // up-front (title + its font), the template consumes #title/#font holes.
  DefEnvironment("{rproof}[]",
    "<ltx:proof class=\"ltx_proof\"><ltx:title font=\"#font\">#title</ltx:title>#body</ltx:proof>", #{
    mode: "internal_vertical",
    properties: |stomach, _opt| {
      let title = DigestText("{\\bfseries Proof:}");
      #{ title: title, font: title }
    }
  });

  // amsmath-style numbered construct: RefStepCounter as the properties
  // closure, plus a string reversion (the `\@@multline` option shape, scaled
  // down). NB `#tags` (an `ltx:tags`) is BLOCK-level and cannot be rendered
  // inside an inline `ltx:text` — doing so makes the document validly
  // auto-close the text to host the block, leaving the template's
  // `</ltx:text>` with nothing to close (a benign-but-logged malformed close).
  // So we render the refnum as a STRING property instead; RefStepCounter is
  // still exercised (it steps the counter and returns its map).
  NewCounter("rqeq");
  DefConstructor("\\numbered{}", "<ltx:text class=\"eq\">(#refnum) #1</ltx:text>", #{
    properties: |stomach, x| { let m = RefStepCounter("rqeq"); m.refnum = CounterValue("rqeq").to_string(); m },
    reversion: "\\numbered{#1}"
  });

  // natbib \cite-style parameter types: star match + two optionals +
  // Semiverbatim keys — the prototype dialect is shared with the macros.
  DefMacro("\\rcite OptionalMatch:* [][] Semiverbatim", |gullet, star, pre, post, keys| {
    "[" + pre + ";" + post + ";" + keys + ";" + star + "]"
  });

  // graphics \Gscale@box-style: {Float} params + a properties closure that
  // COMPUTES from the numeric args (the dual properties/afterDigest pattern).
  DefConstructor("\\gsbox {Float}{Float} {}",
    "<ltx:inline-block class=\"gs\" xscale=\"#xscale\" yscale=\"#yscale\">#3</ltx:inline-block>", #{
    properties: |stomach, xs, ys, _box| #{ xscale: xs, yscale: ys }
  });

  // listings/siunitx-style OptionalKeyVals: the keyval set arrives as the
  // macro's first argument after the gullet (a `KeyVals`, printing as its TeX form).
  DefKeyVal("RH", "lang", "");
  DefKeyVal("RH", "size", "");
  DefMacro("\\kvprobe OptionalKeyVals:RH {}", |gullet, kv, body| {
    "(" + kv + ")" + body
  });

  // sizer + closure-form reversion, each receiving the read-only whatsit first (Perl's `($whatsit, @args)`).
  DefConstructor("\\sized{}", "<ltx:text class=\"sz\">#1</ltx:text>", #{
    sizer: |whatsit| "10pt;8pt;2pt",
    reversion: |whatsit, x| "\\sized{" + x + "}"
  });

  // DefAccent: \racc{o} routes through \lx@applyaccent (combining acute).
  DefAccent("\\racc", "́", "´");

  // DefMathLigature: ":=" collapses to one ASSIGN token (data-form matcher).
  DefMathLigature(":=", "≔", #{ role: "ASSIGN", name: "assign" });

  // DefMathLigature, matcher-CLOSURE form: a Rhai body walking the node
  // chain (read-only Node proxy), merging "!!" into a single double-bang.
  DefMathLigature(|node| {
    if node.qname() != "ltx:XMTok" || node.content() != "!" { return (); }
    let prev = node.prevSibling();
    if prev == () { return (); }
    if prev.qname() == "ltx:XMTok" && prev.content() == "!" {
      #{ n: 2, replacement: "‼", role: "POSTFIX" }
    } else { () }
  });

  // Gullet seams from a macro body (Perl $gullet->readOptional/readArg):
  // \gread[x]{y} -> G(x:y) — mid-expansion stream reads from Rhai.
  DefMacro("\\gread", || {
    let opt = ReadOptional();
    let arg = ReadArg();
    "G(" + opt + ":" + arg + ")"
  });

  // DefRewrite, replace-closure form (replace-by-reinsertion, the native
  // sub[document,nodes] shape): detach the victim, insert a replacement.
  DefConstructor("\\rwvictim{}", "<ltx:text class=\"victim\">#1</ltx:text>");
  DefRewrite(#{ select: "descendant-or-self::ltx:text[@class='victim']" }, |document, nodes| {
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "replaced");
    document.absorbString("REPL");
    document.closeElement("ltx:text");
  });

  // DefRewrite (data form): stamp every biography note at finalization.
  DefRewrite(#{ xpath: "descendant-or-self::ltx:note[@role='biography'][not(@class)]",
                attributes: #{ class: "rw-stamp" } });

  // XML-parser exposure (#350): parse a small (X)HTML snippet and splice the
  // parsed SUBTREE into the tree at the current point — the Rhai analog of Perl
  // BookML's \bmlRawHTML (XML::LibXML->parse_string + $document->appendTree). The
  // snippet arrives as MARKUP (not TeX-escaped text), so the assertion proves it
  // became structured element/attribute/text nodes, not an escaped `&lt;p&gt;`
  // string. `<ltx:rawhtml>` is the schema's xhtml-markup container (Misc class).
  //
  // Namespaces go through the SAME registry the Perl bindings use — these are
  // the Rhai-exposed `RegisterNamespace`/`RegisterDocumentNamespace` helpers
  // (Package.pm:2049-2057). The snippet declares xhtml as its DEFAULT namespace
  // (empty prefix), so re-creating it correctly depends on resolving the URI
  // through this registry; the assertion pins that it lands as xhtml, not ltx.
  // (Core pre-registers xhtml, so these calls are idempotent — they document the
  // flow a binding needs for a namespace core does not already know.)
  RegisterNamespace("xhtml", "http://www.w3.org/1999/xhtml");
  RegisterDocumentNamespace("xhtml", "http://www.w3.org/1999/xhtml");

  DefConstructor("\\rhrawhtml", |document| {
    document.openElement("ltx:rawhtml");
    document.insertXML("<p xmlns=\"http://www.w3.org/1999/xhtml\" class=\"lead\">hi <b>bold</b> x</p>");
    document.closeElement("ltx:rawhtml");
  });

  // The XML-manipulation foundation, exercised as a script author would: parse a
  // FRAGMENT (two sibling roots — rejected by Perl's single-node parseChunk, an
  // intentional divergence), walk and EDIT the parsed nodes while they are still
  // detached, then insert them. Proves the parsed nodes survive being held across
  // statements (they own their document), that node methods work on them exactly
  // as on in-tree nodes, and that edits made before insertion reach the document.
  DefConstructor("\\rhfragment", |document| {
    let nodes = ParseXML("<p xmlns=\"http://www.w3.org/1999/xhtml\">one</p><p xmlns=\"http://www.w3.org/1999/xhtml\">two</p>");
    for n in nodes {
      n.setAttribute("class", "frag-" + n.firstChild().content());
    }
    // Walking UP from a top-level parsed node must find nothing: above it lies
    // only the throwaway `_lxfragment` wrapper a multi-root chunk is parsed
    // inside. Leaking it would let a binding splice `<_lxfragment>` into the page.
    nodes[0].setAttribute("data-top",
      if type_of(nodes[0].parent()) == "()" { "detached" } else { "LEAKED-WRAPPER" });
    document.openElement("ltx:rawhtml");
    document.insertXML(nodes);
    document.closeElement("ltx:rawhtml");
  });
"##;

/// Extra dispatcher: load the sample script when `lxrhaitest` is requested.
fn script_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxrhaitest" {
    Some(latexml_contrib::script_bindings::load_script(SAMPLE).map(|_| ()))
  } else {
    None
  }
}

#[test]
fn script_binding_macro_and_constructor_convert() {
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(script_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage[draft]{lxrhaitest}",
    "\\begin{document}\\twicex{ab} \\myemph{hi} \\uarg{hi} \\uabs{ZZ} \\gp{Z} \\mytext{zz} \\wrap{\\myemph{deep}} \\wrap{\\wrap{\\myemph{deeper}}} \\note{N} \\rot{xx}{yy}{zz2} \\cif{Y}\\cif{} ",
    "body\\fnote{*}{Marked}more\\fnote{}{Plain} \\pnote{dyn} \\snote{st} \\mypi{d1} ",
    "\\begin{rquote}Quotable\\end{rquote} \\begin{bio}{Ada}Pioneer\\end{bio} ",
    "\\begin{biop}{Ada}Idiom\\end{biop} \\begin{rbox}Boxed\\end{rbox} ",
    "\\begin{rvverb}2^3 and a_b\\end{rvverb} ",
    "\\begin{rproof}QED-body\\end{rproof} \\numbered{NUM} \\rcite*[pre][post]{k1,k2} ",
    "\\gsbox{2}{3}{SCL} \\kvprobe[lang=rust]{KVB} \\sized{SZ} \\racc{o} $a := b$ $c!!$ \\gread[x]{y} \\rwvictim{OLD} ",
    "\\rhrawhtml \\rhfragment \\rhpi ",
    "\\endreferences \\setx{hello}\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("conversion with a script binding should succeed");
  let xml = doc.serialize_to_string();

  // No spurious `Error:`/`Fatal:` from any specimen — pins the malformed-close
  // class (a block hole rendered in inline text would auto-close the text and
  // leave the template's `</…>` dangling). Uses the O(1) status counter
  // (`convert_file` reset it at conversion start), not a log-string scan —
  // order-independent and allocation-free.
  use latexml_core::common::error::{LogStatus, get_status};
  assert!(
    get_status(LogStatus::Error) == 0 && get_status(LogStatus::Fatal) == 0,
    "conversion logged errors: {}",
    latexml_core::common::error::get_status_message()
  );

  // NB: the serializer emits the LaTeXML namespace as the default (no `ltx:`
  // prefix), so elements appear unprefixed.
  assert!(
    xml.contains("abab"),
    "macro \\twicex did not expand; xml=\n{xml}"
  );
  assert!(
    xml.contains("<emph>hi</emph>"),
    "imperative constructor \\myemph did not emit its element; xml=\n{xml}"
  );
  // #634: an `Undigested` arg reaches the imperative body as `Tokens` (UnTeX,
  // registered only for Tokens, succeeds) — not a `Digested` handle.
  assert!(
    xml.contains("class=\"uarg\"") && xml.contains("U[hi]"),
    "Undigested arg did not reach the body as Tokens (\\uarg); xml=\n{xml}"
  );
  // #634: `document.absorb(tokens)` — the Perl `$document->absorb($tokens)` port
  // idiom — works on the Undigested Tokens arg.
  assert!(
    xml.contains("class=\"uabs\"") && xml.contains(">ZZ<"),
    "absorb(Tokens) on an Undigested arg failed (\\uabs); xml=\n{xml}"
  );
  assert!(
    xml.contains("class=\"rhai\"") && xml.contains("zz"),
    "template constructor \\mytext did not emit; xml=\n{xml}"
  );
  // Re-entrancy: the nested script constructor (\myemph) ran inside \wrap's
  // body — one script constructor's body triggering another's construction
  // while \wrap's active-context is live. This exercises the raw-pointer
  // re-mint in `script_bindings/mod.rs::with_doc` on the REAL libxml2-backed
  // path; the borrow-aliasing soundness of the pattern is proven separately by
  // the Miri model `latexml_core::runtime_bindings_reentrancy_model` (PR #248 B1).
  assert!(
    xml.contains("<emph>deep</emph>"),
    "re-entrant nested script constructor failed; xml=\n{xml}"
  );
  // Deeper 3-level re-entrancy `\wrap{\wrap{\myemph{deeper}}}` — two outer
  // `absorb`s parked while the innermost body mutates (the worst-case live
  // reborrow depth; mirrors the model's `three_levels` Miri case). `\wrap`'s
  // attribute-less `<text>` wrappers collapse (LaTeXML merges them, as with the
  // single-`\wrap` case above), so the proof is that the innermost content
  // survived all three re-entrant `absorb` levels intact.
  assert!(
    xml.contains("<emph>deeper</emph>"),
    "deep (3-level) re-entrant script construction failed; xml=\n{xml}"
  );
  // Imperative attributes + text (el_attr/el_text).
  assert!(
    xml.contains("class=\"note\""),
    "imperative el_attr/el_text constructor \\note failed; xml=\n{xml}"
  );
  // Variable argument order + omission: \rot{xx}{yy}{zz2} with template
  // "#3#1" must yield "zz2xx" (order #3 then #1) and never "yy" (arg #2 omitted).
  assert!(
    xml.contains("zz2xx") && !xml.contains("yy"),
    "variable-order/omitted-arg handling failed; xml=\n{xml}"
  );
  // Template CONDITIONAL through the real pipeline (#171 AST): \cif{Y} takes the
  // truthy then-branch (<emph>Y</emph>); \cif{} takes the else-branch.
  assert!(
    xml.contains("<emph>Y</emph>"),
    "template conditional then-branch (\\cif{{Y}}) failed; xml=\n{xml}"
  );
  assert!(
    xml.contains("class=\"empty\"") && xml.contains("none"),
    "template conditional else-branch (\\cif{{}}) failed; xml=\n{xml}"
  );
  // \footnote port: `^` float + `?#mark(mark="#mark")()` conditional attribute
  // fed by the afterDigest setProperty hook. \fnote{*}{Marked} must carry the
  // mark; \fnote{}{Plain} must not (the hook skips the empty mark).
  assert!(
    xml.contains("role=\"footnote\"") && xml.contains("mark=\"*\"") && xml.contains("Marked"),
    "footnote port: marked note missing/incomplete; xml=\n{xml}"
  );
  let unmarked = xml
    .split("<note")
    .skip(1)
    .any(|n| n.contains("Plain") && !n.split('>').next().unwrap_or("").contains("mark="));
  assert!(
    unmarked,
    "footnote port: unmarked note should have no mark attribute; xml=\n{xml}"
  );
  // properties-as-closure: #cls hole filled from the computed map.
  assert!(
    xml.contains("class=\"from-dyn\""),
    "properties closure (\\pnote) did not populate #cls; xml=\n{xml}"
  );
  // properties-as-static-map.
  assert!(
    xml.contains("class=\"static-props\""),
    "static properties map (\\snote) did not populate #cls; xml=\n{xml}"
  );
  // #635: reading whatsit properties inside an imperative constructor body via
  // its trailing properties map (.tag "T-Z", .n).
  assert!(
    xml.contains("class=\"gp\"") && xml.contains("T-Z/2"),
    "the trailing properties map did not carry the whatsit properties (\\gp); xml=\n{xml}"
  );
  // PI template through the runtime interpreter.
  assert!(
    xml.contains("<?mypi") && xml.contains("data=\"d1\""),
    "PI template (\\mypi) did not emit; xml=\n{xml}"
  );
  // document.insertPI method (#537), both overloads: bare target + target/attrs.
  assert!(
    xml.contains("<?rhpi") && xml.contains("data=\"imperative\""),
    "document.insertPI(target, attrs) did not emit its PI; xml=\n{xml}"
  );
  assert!(
    xml.contains("<?rhpibare"),
    "document.insertPI(target) bare form did not emit its PI; xml=\n{xml}"
  );
  // DefEnvironment, template form ({quote} port): #body lands inside the element.
  assert!(
    xml.contains("class=\"rhai\"") && xml.contains("Quotable"),
    "environment template ({{rquote}}) did not wrap its body; xml=\n{xml}"
  );
  // DefEnvironment with a required argument ({bio}{} port from cas-dc):
  // faithful-Perl behavior is role+body present and `name=` ABSENT (an env's
  // `#n` at attribute position renders empty in Perl, Rust native, and here —
  // all three verified identical; "Ada" is consumed by the begin's arg read).
  let bio_note = xml
    .split("<note")
    .skip(1)
    .find(|n| n.contains("Pioneer"))
    .expect("bio note missing");
  assert!(
    bio_note.contains("role=\"biography\"")
      && !bio_note.split('>').next().unwrap_or("").contains("name="),
    "environment with arg ({{bio}}{{Ada}}) diverged from faithful-Perl output; xml=\n{xml}"
  );
  // The working idiom ({biop}): env arg → properties closure → #pname hole at
  // attribute position, on a schema-allowed attribute.
  assert!(
    xml.contains("class=\"Ada\"") && xml.contains("Idiom"),
    "environment properties idiom ({{biop}}) failed; xml=\n{xml}"
  );
  // DefEnvironment, imperative form: absorbProperty(\"body\").
  assert!(
    xml.contains("class=\"rbox\"") && xml.contains("Boxed"),
    "imperative environment ({{rbox}}) / absorbProperty failed; xml=\n{xml}"
  );
  // #653: the verbatim env kept `^`/`_` LITERAL — the body renders as text, not
  // a "Script ^ can only appear in math mode" error (the top-of-test 0-error gate
  // also catches that). `\end{rvverb}` still parsed (braces stayed special).
  assert!(
    xml.contains("class=\"rvverb\"") && xml.contains("2^3 and a_b"),
    "verbatim env (StartSemiverbatim) did not keep ^/_ literal; xml=\n{xml}"
  );
  // Wave C: \usepackage[draft] → DeclareOption body ran via ProcessOptions.
  let opt = match state::lookup_value("rh:opt") {
    Some(latexml_core::common::store::Stored::String(s)) => {
      latexml_core::common::arena::to_string(s)
    },
    _ => String::from("<unset>"),
  };
  assert_eq!(
    opt, "draft-on",
    "DeclareOption+ProcessOptions did not fire for [draft]"
  );
  // IEEEproof port: properties closure digests the title; #title/#font holes.
  assert!(
    xml.contains("<proof") && xml.contains("Proof:") && xml.contains("QED-body"),
    "IEEEproof-style ({{rproof}}) properties-digestion failed; xml=\n{xml}"
  );
  // amsmath-style: RefStepCounter (as properties) steps the counter and the
  // refnum (1 after the first step) renders inline alongside the arg.
  assert!(
    xml.contains("class=\"eq\"") && xml.contains("(1)") && xml.contains("NUM"),
    "RefStepCounter-properties constructor (\\numbered) failed; xml=\n{xml}"
  );
  // natbib-style parameter types: star + optionals + semiverbatim keys.
  assert!(
    xml.contains("[pre;post;k1,k2;*]"),
    "natbib-style \\rcite param marshaling failed; xml=\n{xml}"
  );
  // graphics-style {Float} params -> properties closure -> attribute holes.
  assert!(
    xml.contains("class=\"gs\"")
      && xml.contains("xscale=\"2")
      && xml.contains("yscale=\"3")
      && xml.contains("SCL"),
    "Gscale-style (\\gsbox) Float-args properties failed; xml=\n{xml}"
  );
  // OptionalKeyVals macro arg: the dict reaches the body as TeX source.
  assert!(
    xml.contains("rust") && xml.contains("KVB"),
    "OptionalKeyVals (\\kvprobe) marshaling failed; xml=\n{xml}"
  );
  // sizer + closure reversion wire without breaking construction.
  assert!(
    xml.contains("class=\"sz\"") && xml.contains("SZ"),
    "sizer/closure-reversion constructor (\\sized) failed; xml=\n{xml}"
  );
  // DefAccent through \lx@applyaccent: o + combining acute.
  assert!(
    xml.contains("ó") || xml.contains("o\u{0301}"),
    "DefAccent (\\racc) failed; xml=\n{xml}"
  );
  // DefMathLigature: := merged to a single ≔ token with the ASSIGN role.
  assert!(
    xml.contains("≔"),
    "DefMathLigature (:=) did not merge; xml=\n{xml}"
  );
  // Matcher-closure DefMathLigature: !! merged via the Node proxy walk.
  assert!(
    xml.contains("‼"),
    "matcher-closure DefMathLigature (!!) did not merge; xml=\n{xml}"
  );
  // Gullet reads from a Rhai macro body.
  assert!(
    xml.contains("G(x:y)"),
    "gullet seams (\\gread ReadOptional/ReadArg) failed; xml=\n{xml}"
  );
  // Replace-closure rewrite: victim detached, replacement inserted.
  assert!(
    xml.contains("REPL") && xml.contains("class=\"replaced\"") && !xml.contains("OLD"),
    "DefRewrite replace-closure (reinsertion) failed; xml=\n{xml}"
  );
  // DefRewrite: the xpath+attributes rule fired at finalization.
  assert!(
    xml.contains("rw-stamp"),
    "DefRewrite xpath/attributes rule did not fire; xml=\n{xml}"
  );
  // XML-parser exposure (#350): \rhrawhtml parsed the (X)HTML snippet into a
  // STRUCTURED subtree (element + attribute + text) inside <ltx:rawhtml>, NOT an
  // escaped `&lt;p&gt;` text blob. `class="lead"` surviving as a real attribute
  // (real quotes) is the structured signal; the `&lt;p` guard rules out the
  // escaped-text failure mode. Proves `document.insertXML` → native
  // `Document::insert_xml` → `append_tree` (Perl's parse_string + appendTree).
  assert!(
    xml.contains("rawhtml")
      && xml.contains("class=\"lead\"")
      && xml.contains("bold")
      && !xml.contains("&lt;p"),
    "insertXML did not splice a parsed XML subtree; xml=\n{xml}"
  );
  // ...and the absorbed subtree kept its OWN namespace. The snippet declares
  // xhtml as a DEFAULT namespace (empty libxml prefix), so this only holds if the
  // node re-creation resolves the namespace URI through the registered
  // code-namespace map (`RegisterNamespace`) instead of assuming an empty prefix
  // means ltx. Mislabelling these `ltx:p`/`ltx:b` would strip exactly what the
  // XHTML post-processor keys on (`copy-foreign` matches `xhtml:*`), silently
  // dropping the raw HTML from the final output.
  assert!(
    xml.contains("http://www.w3.org/1999/xhtml") || xml.contains("xhtml:p"),
    "insertXML lost the snippet's xhtml namespace (mislabelled as ltx?); xml=\n{xml}"
  );
  // The XML-manipulation foundation (#350): `\rhfragment` parsed a two-root
  // FRAGMENT — which Perl's single-node parseChunk rejects — held the parsed
  // nodes across statements (they own their document), EDITED each one while it
  // was still detached, and inserted them. Both `class="frag-*"` values prove all
  // three: the fragment survived whole (two nodes, not one), the nodes were still
  // valid when written to, and the pre-insertion edits reached the document.
  assert!(
    xml.contains("frag-one") && xml.contains("frag-two"),
    "ParseXML fragment round-trip failed (both edited siblings should be present); xml=\n{xml}"
  );
  // ...and walking up from a top-level parsed node found nothing, so the
  // throwaway `_lxfragment` wrapper a multi-root chunk is parsed inside stays
  // invisible to scripts — it must never be reachable, let alone insertable.
  assert!(
    xml.contains("data-top=\"detached\""),
    "parent() of a top-level ParseXML node leaked the fragment wrapper; xml=\n{xml}"
  );
  assert!(
    !xml.contains("_lxfragment"),
    "the internal fragment wrapper reached the document; xml=\n{xml}"
  );

  // Primitive seam: the digestion-time side-effect persisted into State — the argument's Tokens, as Perl's
  // `($stomach, @args)` stores them (W3RD2b; a string before).
  let stored = state::lookup_value("script:x");
  let val = match stored {
    Some(latexml_core::common::store::Stored::Tokens(t)) => Some(t.to_string()),
    _ => None,
  };
  assert_eq!(
    val.as_deref(),
    Some("hello"),
    "primitive \\setx side-effect not observed in State"
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// #680 (xworld21): a mixed-content FOREIGN element (xhtml) injected into
/// `<ltx:rawhtml>` must serialize INLINE — the serializer must not inject
/// indentation whitespace around its text, which HTML treats as significant.
/// The serializer's schema-based indentation decides `noindent` from
/// `can_contain(tag, #PCDATA)`, but its `SymStr` entry point `can_contain_sym`
/// lacked the `ns:*` namespace-wildcard fallback that the `&str` `can_contain`
/// already had — so `can_contain(xhtml:b, #PCDATA)` wrongly returned false
/// (the model has no `xhtml:b`, only the `xhtml:*` wildcard from `ltx:rawhtml`'s
/// content model) and `<xhtml:b>bold</xhtml:b>` was indented to
/// `<xhtml:b>\nbold          </xhtml:b>`, corrupting the emphasized text. The
/// two `can_contain` variants are now one faithful implementation.
#[test]
fn rawhtml_foreign_mixed_content_serializes_inline() {
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(script_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage[draft]{lxrhaitest}",
    "\\begin{document}\\rhrawhtml\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("conversion with a script binding should succeed");
  let xml = doc.serialize_to_string();

  // The mixed content serializes on one line, verbatim: no newline/indent is
  // injected inside `<xhtml:b>`, and the text nodes "hi " / " x" keep their
  // single spaces around the inline `<b>`.
  assert!(
    xml.contains("<xhtml:p class=\"lead\">hi <xhtml:b>bold</xhtml:b> x</xhtml:p>"),
    "rawhtml mixed foreign content was indented (whitespace injected around text nodes):\n{xml}"
  );
  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// #321: `LookupDefinition(cs).pushBeforeConstruct/pushAfterConstruct` — the
/// BookML shape (`push(@{ $$def{afterConstruct} }, sub{…})`) driven end-to-end
/// through a real conversion, so the construct hooks fire with a LIVE Document.
/// A binding defines `\bmlwrap{X}` → `<text class="w">X</text>`, then patches it
/// to absorb an ordered marker BEFORE construction (into the enclosing node) and
/// another AFTER — proving both construct-hook families run, in order.
const HOOK_SAMPLE: &str = r##"
  DefConstructor("\\bmlwrap{}", "<ltx:text class=\"w\">#1</ltx:text>");
  let d = LookupDefinition("\\bmlwrap");
  d.pushBeforeConstruct(|document| { document.absorbString("BMLB"); });
  d.pushAfterConstruct(|document| { document.absorbString("BMLA"); });

  // The actual BookML shape: patch a REAL kernel constructor (\rule, a locked-or-not
  // engine DefConstructor) — proving LookupDefinition resolves an already-installed
  // kernel def AND the push installs despite the binding-time lock (bindings run
  // UNLOCKED, Perl Package.pm:loadLTXML `local $UNLOCKED = 1`).
  LookupDefinition("\\rule").pushAfterConstruct(|document| { document.absorbString("RULEHOOK"); });

  // BookML's `\hrule` hook closes the open inline container (#805, brucemiller/LaTeXML#2882): `\leaders`
  // must open none for its rule, or the hook closes it and `\leaders` errs closing it again.
  LookupDefinition("\\hrule").unshiftBeforeConstruct(|document| { document.maybeCloseElement("ltx:text"); });
"##;

fn hook_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxhooktest" {
    Some(latexml_contrib::script_bindings::load_script(HOOK_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

#[test]
fn lookup_definition_pushes_construct_hooks_end_to_end() {
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(hook_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxhooktest}",
    "\\begin{document}\\bmlwrap{MID}\\rule{1pt}{2pt}\\par C\\hrulefill D\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("conversion with pushed construct hooks should succeed");
  let xml = doc.serialize_to_string();

  use latexml_core::common::error::{LogStatus, get_status};
  assert!(
    get_status(LogStatus::Error) == 0 && get_status(LogStatus::Fatal) == 0,
    "conversion logged errors: {}",
    latexml_core::common::error::get_status_message()
  );

  // Both pushed construct hooks fired, and in order: beforeConstruct's marker
  // precedes the construct's own content, afterConstruct's follows it.
  let (b, m, a) = (xml.find("BMLB"), xml.find("MID"), xml.find("BMLA"));
  assert!(
    b.is_some() && m.is_some() && a.is_some(),
    "a pushed construct hook did not fire; xml=\n{xml}"
  );
  assert!(
    b < m && m < a,
    "construct hooks ran out of order (before < content < after expected); xml=\n{xml}"
  );

  // The BookML case: the afterConstruct pushed onto the REAL kernel `\rule`
  // fired — proving the push installed over a kernel definition (lock bypassed
  // during binding load) and ran during the real conversion.
  assert!(
    xml.contains("<rule") && xml.contains("RULEHOOK"),
    "pushAfterConstruct onto the kernel \\rule did not fire; xml=\n{xml}"
  );
  // #805: 0 errors (above; before, 1 "Attempt to close </ltx:text>, which isn't open"), the rule the leader itself
  assert!(
    xml.contains(r#"<p>C<rule class="ltx_leader" height="1px" width="100%"/>D</p>"#),
    "the leader rule under BookML's \\hrule hook; xml=\n{xml}"
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// Option-bag parity, end-to-end: `DefPrimitive`/`DefMath` accept
/// `beforeDigest`/`afterDigest` closures and `DefEnvironment` accepts
/// `afterDigestBody` — the same flexary, unordered options the compile-time
/// `Def*!` macros take. Driven through a real conversion (afterDigestBody needs a
/// captured environment body). Each hook records a state side-effect we read back.
/// The Document XML surface a COMPILE-TIME binding (`_sty.rs`/`_cls.rs`) uses,
/// exposed to the runtime layer so the two do not diverge (issue #350: "expose it
/// in rhai in full generality, so that the interfaces are comparable in the
/// runtime and compile-time layers"). Every method below is named after its Perl
/// `Core/Document.pm` original.
const XMLAPI_SAMPLE: &str = r##"
  // A tagged block to query and mutate:
  //   <ltx:text class="#1"><ltx:emph>#1-inner</ltx:emph></ltx:text>
  DefConstructor("\\xqbuild{}", |document, cls| {
    let c = ToString(cls);
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", c);
    document.openElement("ltx:emph");
    document.absorbString(c + "-inner");
    document.closeElement("ltx:emph");
    document.closeElement("ltx:text");
  });

  // insertElement (Perl `insertElement`) — the element counterpart that
  // `insertXML` is named after — plus addClass, generateID, getNode, getElement.
  DefConstructor("\\xqinsert", |document| {
    let n = document.insertElement("ltx:text", #{ class: "ins-elem" });
    document.addClass(n, "ins-extra");
    document.generateID(n, "xq");
    AssignValue("xq:insqname", n.qname(), "global");
    AssignValue("xq:insid", n.getAttribute("xml:id"), "global");
    AssignValue("xq:cur", document.getNode().qname(), "global");
    AssignValue("xq:elem", document.getElement().qname(), "global");
  });

  // findnodes / findnode (Perl `findnodes`/`findnode`), whole-document and
  // scoped to a node — the query half a script had no way to reach before.
  DefConstructor("\\xqfind", |document| {
    let hits = document.findnodes("//ltx:text[@class]");
    AssignValue("xq:count", "" + hits.len(), "global");
    let one = document.findnode("//ltx:text[contains(@class,'ins-elem')]");
    AssignValue("xq:one", one.getAttribute("class"), "global");
    let keep = document.findnode("//ltx:text[@class='keep']");
    AssignValue("xq:scoped", "" + document.findnodes(".//ltx:emph", keep).len(), "global");
    AssignValue("xq:missing",
      if type_of(document.findnode("//ltx:nosuch")) == "()" { "unit" } else { "BAD" }, "global");
  });

  // Structural manipulation: rename / remove / unwrap / wrap / appendClone /
  // replaceNode (Perl renameNode, removeNode, unwrapNodes, wrapNodes,
  // appendClone, replaceNode).
  DefConstructor("\\xqmutate", |document| {
    document.renameNode(document.findnode("//ltx:text[@class='rename']"), "ltx:emph");
    document.removeNode(document.findnode("//ltx:text[@class='remove']"));
    document.unwrapNodes(document.findnode("//ltx:text[@class='unwrap']"));
    let w = document.wrapNodes("ltx:text", [document.findnode("//ltx:text[@class='wrap']")]);
    document.addClass(w, "wrapper");
    document.appendClone(document.findnode("//ltx:text[@class='keep']"),
                         [document.findnode("//ltx:text[@class='clone']")]);
    document.replaceNode(document.findnode("//ltx:text[@class='replace']"),
                         [document.findnode("//ltx:text[@class='mover']")]);
  });

  // openElementAt / closeElementAt (Perl `openElementAt`/`closeElementAt`):
  // build at an explicit node instead of the current insertion point.
  DefConstructor("\\xqat", |document| {
    let target = document.findnode("//ltx:text[@class='at']");
    let n = document.openElementAt(target, "ltx:emph", #{ class: "at-child" });
    document.closeElementAt(n);
  });

  // A PARSED node may only enter the document through insertXML, which
  // re-creates it. Handing one to a node-splicing method would move a node
  // still owned by the throwaway parse document into ours — a use-after-free
  // once the script drops the handle. Must be a clean error, not a segfault.
  DefConstructor("\\xqforeign", |document| {
    let parsed = ParseXML("<b>x</b>");
    let target = document.findnode("//ltx:text[@class='keep']");
    try {
      document.replaceNode(target, parsed);
      AssignValue("xq:foreign", "ACCEPTED-A-PARSED-NODE", "global");
    } catch (e) {
      AssignValue("xq:foreign", "rejected", "global");
      AssignValue("xq:foreignmsg", "" + e, "global");
    }
  });

  // renameNode on an ORPHAN: `Document::rename_node` panics on a node with no
  // parent, which from an untrusted script would abort the conversion (and with
  // panic=abort, the process). Must be a clean error instead.
  DefConstructor("\\xqorphan", |document| {
    let orphan = document.findnode("//ltx:text[@class='orphan']");
    document.removeNode(orphan);
    try {
      document.renameNode(orphan, "ltx:emph");
      AssignValue("xq:orphan", "RENAMED-AN-ORPHAN", "global");
    } catch (e) {
      AssignValue("xq:orphan", "rejected", "global");
      AssignValue("xq:orphanmsg", "" + e, "global");
    }
  });

  // canContain / floatToElement (Perl `canContain`/`floatToElement`, #594): the
  // schema query + insertion-point search a binding uses to place an element
  // where the model allows (the motivating case: patching \hrule/\vrule).
  DefConstructor("\\xqmodel", |document| {
    // qname/qname form — stable schema facts.
    AssignValue("xq:cc_p_text", if document.canContain("ltx:p", "#PCDATA") {"yes"} else {"no"}, "global");
    AssignValue("xq:cc_p_sec",  if document.canContain("ltx:p", "ltx:section") {"yes"} else {"no"}, "global");
    // node form (the documented `canContain(node, "#PCDATA")` use) must agree
    // with the qname form for that same node's tag.
    let here = document.getNode();
    let qn = here.qname();
    AssignValue("xq:cc_node_agrees",
      if document.canContain(here, "#PCDATA") == document.canContain(qn, "#PCDATA") {"yes"} else {"no"}, "global");
    // floatToElement returns the PREVIOUS insertion point to setNode back to.
    let before = document.getNode().qname();
    let saved = document.floatToElement("ltx:para");
    AssignValue("xq:float_kind", type_of(saved), "global");
    if type_of(saved) != "()" { document.setNode(saved); }
    AssignValue("xq:float_restored",
      if document.getNode().qname() == before {"yes"} else {"no"}, "global");
  });
"##;

fn xmlapi_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxxmlapitest" {
    Some(latexml_contrib::script_bindings::load_script(XMLAPI_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

/// The runtime layer reaches the same Document XML surface the compile-time
/// layer does — query (`findnodes`/`findnode`), element insertion
/// (`insertElement`), and structural edits — and the two hazards that surface
/// creates for an untrusted script are contained rather than fatal.
#[test]
fn document_xml_api_matches_the_compile_time_surface() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(xmlapi_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxxmlapitest}\\begin{document}",
    "\\xqinsert ",
    "\\xqbuild{keep}\\xqbuild{rename}\\xqbuild{remove}\\xqbuild{unwrap}",
    "\\xqbuild{wrap}\\xqbuild{clone}\\xqbuild{replace}\\xqbuild{mover}",
    "\\xqbuild{at}\\xqbuild{orphan}",
    "\\xqfind \\xqmutate \\xqat \\xqforeign \\xqorphan ",
    "some text \\xqmodel ",
    "\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("the Document XML surface must not abort the conversion");
  let xml = doc.serialize_to_string();

  let g = |k: &str| match state::lookup_value(k) {
    Some(latexml_core::common::store::Stored::String(s)) => {
      latexml_core::common::arena::to_string(s)
    },
    _ => String::new(),
  };

  // ── insertElement / addClass / generateID / getNode / getElement ──
  assert_eq!(
    g("xq:insqname"),
    "ltx:text",
    "insertElement returned the new node"
  );
  assert!(
    g("xq:insid").contains("xq"),
    "generateID did not stamp the requested prefix, or getAttribute could not \
     read the namespaced xml:id back; got {:?}",
    g("xq:insid")
  );
  assert!(
    xml.contains("ins-elem") && xml.contains("ins-extra"),
    "insertElement/addClass did not reach the document; xml=\n{xml}"
  );
  assert!(
    !g("xq:cur").is_empty() && !g("xq:elem").is_empty(),
    "getNode/getElement returned nothing: cur={:?} elem={:?}",
    g("xq:cur"),
    g("xq:elem")
  );

  // ── findnodes / findnode ──
  assert!(
    g("xq:count").parse::<usize>().unwrap_or(0) >= 10,
    "findnodes did not see the built blocks; count={:?}",
    g("xq:count")
  );
  assert!(
    g("xq:one").contains("ins-elem"),
    "findnode returned the wrong node; got {:?}",
    g("xq:one")
  );
  assert_eq!(
    g("xq:scoped"),
    "1",
    "findnodes scoped to a node over-matched"
  );
  assert_eq!(
    g("xq:missing"),
    "unit",
    "findnode with no match must be (), not an error"
  );

  // ── structural manipulation ──
  assert!(
    xml.contains("<ltx:emph class=\"rename\"") || xml.contains("class=\"rename\""),
    "renameNode did not retag the node; xml=\n{xml}"
  );
  assert!(
    !xml.contains("remove-inner"),
    "removeNode left its subtree behind; xml=\n{xml}"
  );
  assert!(
    xml.contains("unwrap-inner") && !xml.contains("class=\"unwrap\""),
    "unwrapNodes must drop the wrapper but keep its children; xml=\n{xml}"
  );
  assert!(
    xml.contains("wrapper"),
    "wrapNodes did not create the wrapping element; xml=\n{xml}"
  );
  assert_eq!(
    xml.matches("clone-inner").count(),
    2,
    "appendClone should have produced a second copy; xml=\n{xml}"
  );
  assert!(
    xml.contains("mover-inner"),
    "replaceNode lost the replacement node; xml=\n{xml}"
  );

  // ── openElementAt / closeElementAt ──
  assert!(
    xml.contains("at-child"),
    "openElementAt/closeElementAt did not build at the target node; xml=\n{xml}"
  );

  // ── the two hazards are contained ──
  assert_eq!(
    g("xq:foreign"),
    "rejected",
    "a PARSED node was spliced in directly — that is a use-after-free once the \
     script drops its handle; it must be routed through insertXML"
  );
  // ...and it was OUR guard that refused it, not some unrelated failure.
  assert!(
    g("xq:foreignmsg").contains("insertXML") && g("xq:foreignmsg").contains("ParseXML"),
    "replaceNode failed for the wrong reason: {:?}",
    g("xq:foreignmsg")
  );
  assert_eq!(
    g("xq:orphan"),
    "rejected",
    "renameNode on an orphan reached Document::rename_node's panic"
  );
  assert!(
    g("xq:orphanmsg").contains("no parent"),
    "renameNode failed for the wrong reason: {:?}",
    g("xq:orphanmsg")
  );
  assert!(
    get_status(LogStatus::Fatal) == 0,
    "the XML surface escalated to Fatal: {}",
    latexml_core::common::error::get_status_message()
  );

  // ── canContain / floatToElement (#594) ──
  assert_eq!(
    g("xq:cc_p_text"),
    "yes",
    "canContain(qname, #PCDATA): ltx:p must be able to hold text"
  );
  assert_eq!(
    g("xq:cc_p_sec"),
    "no",
    "canContain(qname, qname): ltx:p must NOT be able to hold an ltx:section"
  );
  assert_eq!(
    g("xq:cc_node_agrees"),
    "yes",
    "canContain(node, ..) must agree with canContain(qname, ..) for that node's tag"
  );
  assert_eq!(
    g("xq:float_kind"),
    "Node",
    "floatToElement must return the previous insertion point as a Node, got {:?}",
    g("xq:float_kind")
  );
  assert_eq!(
    g("xq:float_restored"),
    "yes",
    "the Node floatToElement returned must setNode back to the original point"
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// One throwing body of every binding KIND. The failure-isolation contract
/// (`script_bindings_plan.md` §"Failure isolation") says a bad binding "degrades
/// only that package … it can never crash, hang, or corrupt a conversion";
/// before this, every `wire_*` trampoline mapped a Rhai error straight to a hard
/// `Error::from`, so one `throw` — or one typo'd method name, or a
/// `max_operations` breach — took the whole document with it.
const THROW_SAMPLE: &str = r##"
  DefMacro("\\thrmacro", || { throw "macro boom"; });
  DefPrimitive("\\thrprim", || { throw "primitive boom"; });
  DefConstructor("\\thrctor", |document| {
    document.openElement("ltx:text");
    throw "constructor boom";
  });
  DefConditional("\\ifthrcond", || { throw "conditional boom"; });
  DefConstructor("\\thrprops{}", "<ltx:text class=\"#cls\">#1</ltx:text>", #{
    properties: |stomach, x| { throw "properties boom"; }
  });
  DefConstructor("\\thrbefore{}", "<ltx:text class=\"thr-before\">#1</ltx:text>", #{
    beforeDigest: || { throw "beforeDigest boom"; }
  });
  DefConstructor("\\thrafter{}", "<ltx:text class=\"thr-after\">#1</ltx:text>", #{
    afterDigest: || { throw "afterDigest boom"; }
  });
  DefConstructor("\\thrconstruct{}", "<ltx:text class=\"thr-construct\">#1</ltx:text>", #{
    afterConstruct: || { throw "afterConstruct boom"; }
  });
  DefColumnType("Z", || { throw "column type boom"; });
  DefRewrite(#{ xpath: "descendant-or-self::ltx:text[@class='thr-rw']" },
             |nodes| { throw "rewrite boom"; });
  DefMathLigature(|document, node| { throw "matcher boom"; });
"##;

fn throw_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxthrowtest" {
    Some(latexml_contrib::script_bindings::load_script(THROW_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

/// A failing script body degrades ITS OWN binding; the conversion completes.
#[test]
fn a_throwing_script_body_degrades_only_its_binding() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(throw_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxthrowtest}\\begin{document}",
    "ALPHA \\thrmacro BETA \\thrprim GAMMA \\thrctor DELTA ",
    "\\thrprops{P} EPSILON \\thrbefore{B} ZETA \\thrafter{A} ETA ",
    "\\ifthrcond THETA\\fi IOTA \\thrconstruct{C} KAPPA ",
    "\\begin{tabular}{Z}cell\\end{tabular} LAMBDA $a+b$ MU",
    "\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("a throwing script body must not abort the conversion");
  let xml = doc.serialize_to_string();

  // Every marker AROUND the failing bindings survived — the blast radius was
  // one binding each, not the document.
  for marker in [
    "ALPHA", "BETA", "GAMMA", "DELTA", "EPSILON", "ZETA", "ETA", "IOTA", "KAPPA", "LAMBDA", "MU",
  ] {
    assert!(
      xml.contains(marker),
      "content around a failing binding was lost at {marker}; xml=\n{xml}"
    );
  }
  // The neutral value a contained failure falls back to must be EMPTY, never a
  // stringified `()` leaking into the page — three of the sites feed it straight
  // into `dynamic_to_string` and on into the token stream.
  assert!(
    xml.contains("BETA") && !xml.contains("()"),
    "a contained failure leaked its neutral value into the document; xml=\n{xml}"
  );
  // Each failure was reported, not swallowed.
  assert!(
    get_status(LogStatus::Error) >= 7,
    "expected one Error: per failing binding kind, got {}",
    get_status(LogStatus::Error)
  );
  // ...and none of them escalated the conversion away.
  assert!(
    get_status(LogStatus::Fatal) == 0,
    "a contained script failure still went Fatal: {}",
    latexml_core::common::error::get_status_message()
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

// #638: a raw-HTML binding (BookML `\bmlRawHTML`) that ParseXML+insertXML a
// foreign `xhtml:div` while a non-default font encoding is active.
const RAWHTML_SAMPLE: &str = r##"
  DefConstructor("\\bmlraw{}", |document, rawhtml| {
    let nodes = ParseXML("<div xmlns='http://www.w3.org/1999/xhtml'>" + ToString(rawhtml) + "</div>");
    document.openElement("ltx:rawhtml");
    document.insertXML(nodes);
    document.closeElement("ltx:rawhtml");
  });
"##;

fn rawhtml_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxrawhtmltest" {
    Some(latexml_contrib::script_bindings::load_script(RAWHTML_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

/// #638: the font `encoding` is a FontMap-lookup key, meaningless as an output
/// attribute — no ltx element declares it, so it must never appear. It used to
/// leak onto a foreign `xhtml:div` a `\bmlRawHTML`-style binding splices in under
/// `\fontencoding{T1}\selectfont` (the div's `attribute *` schema wildcard accepts
/// anything), producing `<xhtml:div encoding="T1">`. `relative_to` no longer emits
/// it, so it appears nowhere.
#[test]
fn raw_html_insertxml_does_not_leak_font_encoding() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(rawhtml_dispatch));

  // A non-default font encoding is active when the raw HTML is spliced.
  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxrawhtmltest}\\begin{document}",
    "\\fontencoding{T1}\\selectfont\\bmlraw{leaked}",
    "\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("raw-html conversion should succeed");
  let xml = doc.serialize_to_string();

  assert!(
    get_status(LogStatus::Error) == 0 && get_status(LogStatus::Fatal) == 0,
    "conversion logged errors: {}",
    latexml_core::common::error::get_status_message()
  );
  // The div and its content are present …
  assert!(
    xml.contains("<rawhtml") && xml.contains("leaked") && xml.contains("div"),
    "raw html was not inserted; xml=\n{xml}"
  );
  // … and no font `encoding` attribute appears anywhere in the output.
  assert!(
    !xml.contains("encoding=\"T1\""),
    "font encoding leaked as an output attribute (#638); xml=\n{xml}"
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

const OPTBAG_SAMPLE: &str = r##"
  DefPrimitive("\\optbagprim", || { AssignValue("optbag:body", "X", "global"); }, #{
    beforeDigest: || { AssignValue("optbag:before", "B", "global"); },
    afterDigest:  || { AssignValue("optbag:after", "A", "global"); }
  });
  DefEnvironment("{optbagenv}", "<ltx:text class=\"optbagenv\">#body</ltx:text>", #{
    mode: "text",
    afterDigestBody: || { AssignValue("optbag:afterbody", "yes", "global"); }
  });
"##;

fn optbag_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxoptbagtest" {
    Some(latexml_contrib::script_bindings::load_script(OPTBAG_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

#[test]
fn option_bag_digest_hooks_end_to_end() {
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(optbag_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxoptbagtest}",
    "\\begin{document}\\optbagprim\\begin{optbagenv}Z\\end{optbagenv}\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("conversion with option-bag digest hooks should succeed");
  let _ = doc.serialize_to_string();

  let g = |k: &str| match state::lookup_value(k) {
    Some(latexml_core::common::store::Stored::String(s)) => {
      latexml_core::common::arena::to_string(s)
    },
    _ => String::new(),
  };
  // DefPrimitive option-bag beforeDigest + body + afterDigest all fired.
  assert_eq!(
    g("optbag:before"),
    "B",
    "DefPrimitive beforeDigest option did not run"
  );
  assert_eq!(g("optbag:body"), "X", "DefPrimitive body did not run");
  assert_eq!(
    g("optbag:after"),
    "A",
    "DefPrimitive afterDigest option did not run"
  );
  // DefEnvironment afterDigestBody fired after the captured body digested.
  assert_eq!(
    g("optbag:afterbody"),
    "yes",
    "DefEnvironment afterDigestBody option did not run"
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// Default `.rhai` FILE discovery (no embedder dispatcher): a
/// `<name>.sty.rhai` next to the document is found via the searchpath
/// machinery and loaded on `\usepackage{<name>}` — the downstream
const BADXML_SAMPLE: &str = r##"
  // Two ways to get malformed markup into the document, each of which MUST
  // degrade only itself: parse-and-insert in one call, and the standalone parser.
  DefConstructor("\\rhbadxml", |document| {
    document.insertXML("<p>unclosed");
  });
  DefConstructor("\\rhbadparse", |document| {
    let nodes = ParseXML("<p>a & b</p>");
    document.insertXML(nodes);
  });
"##;

fn badxml_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxbadxmltest" {
    Some(latexml_contrib::script_bindings::load_script(BADXML_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

/// Malformed markup DEGRADES ONE BINDING, it does not abort the conversion and
/// it does not silently vanish.
///
/// This is the contract that makes rejecting malformed input (rather than
/// letting libxml "recover" it, which silently DESTROYS content — see
/// `common::xml::parse_chunk`) safe to impose: the author gets a loud `Error:`
/// naming the snippet, everything around it still converts.
#[test]
fn malformed_insert_xml_degrades_the_binding_not_the_conversion() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(badxml_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxbadxmltest}",
    "\\begin{document}BEFORE \\rhbadxml MIDDLE \\rhbadparse AFTER\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("a malformed chunk must not abort the conversion");
  let xml = doc.serialize_to_string();

  // The surrounding document is intact — the failure was contained.
  assert!(
    xml.contains("BEFORE") && xml.contains("MIDDLE") && xml.contains("AFTER"),
    "a malformed chunk swallowed neighbouring content; xml=\n{xml}"
  );
  // Nothing was salvaged into the tree: recovery mode would have inserted a
  // repaired `<p>` here, which is precisely the silent content mangling we
  // refuse. `insertXML` inserts all of the markup or none of it.
  assert!(
    !xml.contains("unclosed"),
    "malformed markup was salvaged into the document instead of rejected; xml=\n{xml}"
  );
  // And it was LOUD: reported as an error, never a silent skip. (`\rhbadparse`
  // raises its own script error from ParseXML, so both paths are covered.)
  assert!(
    get_status(LogStatus::Error) > 0,
    "malformed markup was dropped silently — no Error: was logged"
  );
  assert!(
    get_status(LogStatus::Fatal) == 0,
    "a malformed chunk escalated to Fatal: {}",
    latexml_core::common::error::get_status_message()
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// customize-without-recompiling story for the single-file binary.
#[test]
fn script_binding_discovered_from_file() {
  use latexml::converter::Converter;
  use latexml_core::common::{Config, OutputFormat};

  // Auto-cleaning, uniquely-named temp dir (RAII: removed on drop, incl. panic),
  // so the fixture never leaks into /tmp or collides across runs.
  let dir = tempfile::tempdir().expect("tempdir");
  std::fs::write(
    dir.path().join("lxdisc.sty.rhai"),
    r#"DefMacro("\\discmark", || "DISCOVERED");"#,
  )
  .expect("write rhai");
  let tex = dir.path().join("disc.tex");
  std::fs::write(
    &tex,
    "\\documentclass{article}\\usepackage{lxdisc}\\begin{document}\\discmark\\end{document}",
  )
  .expect("write tex");

  let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
  let cfg = Config {
    format: OutputFormat::XML,
    ..Config::default()
  };
  let mut c = Converter::from_config(cfg);
  c.initialize_session().expect("initialize");
  let r = c.convert(tex.to_string_lossy().to_string());
  let xml = r.result.expect("conversion should produce a document");
  assert!(
    xml.contains("DISCOVERED"),
    "discovered .rhai binding did not load/expand; xml=\n{xml}"
  );
  latexml_core::reset_thread_engine();
}

/// issue #627: a `RequiredKeyVals`/`OptionalKeyVals` argument reaches a
/// *constructor* closure body as a digested `KeyVals` handle (not a string), so
/// a script needs two things the surface did not yet provide:
///   1. `GetKeyVals(kv)` must accept that Digested and return a map — `GetKeyVal`
///      already accepts both, `GetKeyVals` took only a string.
///   2. `UnTeX(Revert(kv))` must keep the VALUES. `KeyVals::revert` iterated the
///      raw `value`, which digestion (`be_digested`) has already `take()`n —
///      leaving only `digested_value` — so it emitted bare keys ("lang,size").
const KVMAP_SAMPLE: &str = r##"
  DefKeyVal("KVM", "lang", "");
  DefKeyVal("KVM", "size", "");
  DefConstructor("\\kvmap RequiredKeyVals:KVM", |document, kv| {
    let m = GetKeyVals(kv);
    document.openElement("ltx:text");
    document.setAttribute(document.getNode(), "class", "kvmap");
    document.absorbString("map.lang=" + m["lang"] + " map.size=" + m["size"]
      + " rev=" + UnTeX(Revert(kv)));
    document.closeElement("ltx:text");
  });
"##;

fn kvmap_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  if base == "lxkvmaptest" {
    Some(latexml_contrib::script_bindings::load_script(KVMAP_SAMPLE).map(|_| ()))
  } else {
    None
  }
}

#[test]
fn getkeyvals_accepts_a_digested_and_revert_keeps_values() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(kvmap_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxkvmaptest}",
    "\\begin{document}\\kvmap{lang=rust,size=big}\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("conversion with a digested-KeyVals script binding should succeed");
  let xml = doc.serialize_to_string();

  // GetKeyVals(digested) produced a map whose VALUES are present (bug 1). A
  // string-only GetKeyVals throws on the Digested, degrading the whole binding —
  // so the element never appears at all.
  assert!(
    xml.contains("map.lang=rust") && xml.contains("map.size=big"),
    "GetKeyVals did not turn the digested KeyVals into a value-bearing map; xml=\n{xml}"
  );
  // Revert(kv) keeps the values, not just the keys (bug 2): post-digestion the
  // raw value is taken, so revert must fall back to the digested value. The
  // `{}` around each value is standard keyval reversion (Perl `rebrace` +
  // `$keytype->revert`); the point is the values are PRESENT, not bare keys.
  assert!(
    xml.contains("rev=lang={rust},size={big}"),
    "UnTeX(Revert(kv)) dropped the values (bare keys only); xml=\n{xml}"
  );
  // The binding ran clean — no thrown script body.
  assert!(
    get_status(LogStatus::Error) == 0 && get_status(LogStatus::Fatal) == 0,
    "the digested-KeyVals binding logged errors: {}",
    latexml_core::common::error::get_status_message()
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// A Rhai rewrite's `scope` is a Perl scope pattern (`label:…`, `id:…`): `scope_of` kept only
/// `local`/`global` and dropped `label:sec:in`, so the rule stamped every mark in the document
/// (57as review). Only the mark in the labelled section is stamped.
const RW_SCOPE_SAMPLE: &str = r##"
  DefConstructor("\\rwmark{}", "<ltx:text class=\"rwscope\">#1</ltx:text>");
  DefRewrite(#{ scope: "label:sec:in", xpath: "descendant-or-self::ltx:text[@class='rwscope']",
                attributes: #{ class: "rwscope-in" } });
"##;

fn rw_scope_dispatch(request: &str) -> Option<Result<()>> {
  let base = request.split('.').next().unwrap_or(request);
  (base == "lxrwscopetest")
    .then(|| latexml_contrib::script_bindings::load_script(RW_SCOPE_SAMPLE).map(|_| ()))
}

#[test]
fn a_rewrite_scope_names_its_unit() {
  use latexml_core::common::error::{LogStatus, get_status};
  let mut latexml = Core::new(CoreOptions {
    verbosity: Some(-2),
    include_comments: Some(false),
    ..CoreOptions::default()
  });
  state::set_bindings_dispatch(latexml_core::common::native_dispatcher(
    latexml_package::dispatch,
  ));
  state::add_binding_names(latexml_package::binding_names());
  state::set_extra_bindings_dispatch(Rc::new(rw_scope_dispatch));

  let tex = concat!(
    "literal:\\documentclass{article}\\usepackage{lxrwscopetest}\\begin{document}",
    "\\section{In}\\label{sec:in}\\rwmark{INSIDE}\\section{Out}\\rwmark{OUTSIDE}",
    "\\end{document}"
  );
  let doc = latexml
    .convert_file(tex.to_string())
    .expect("a scoped rewrite must convert");
  let xml = doc.serialize_to_string();
  assert!(
    get_status(LogStatus::Error) == 0 && get_status(LogStatus::Fatal) == 0,
    "conversion logged errors; xml=\n{xml}"
  );
  latexml::util::test::assert_element(
    &xml,
    "text",
    &[r#"class="rwscope-in""#],
    r#"<text class="rwscope-in">INSIDE</text>"#,
  );
  latexml::util::test::assert_element(
    &xml,
    "text",
    &[r#"class="rwscope""#],
    r#"<text class="rwscope">OUTSIDE</text>"#,
  );

  drop(latexml);
  latexml_core::reset_thread_engine();
}

/// #792: a Rhai `Fatal()` prints ONE `Fatal:` line (Perl `Fatal` logs once, then dies), wherever it is
/// raised: at a binding's top level, inside a body, by `Error()` past MAX_ERRORS, or in a binding another
/// binding loads; and no `Warning:` beside it (Perl prints the one line). A Fatal a script CATCHES was printed at its
/// raise; a later plain error stays its own contained `Error:script:` and the document carries on.
/// (row name, the `.sty.rhai` files, the document body, the messages the `Fatal:` lines name, the contained
/// `Error:script:` lines, the `Warning:` lines, every `<p>` of the output, whole). A binding's top-level
/// throw is its own Fatal, as Perl's `Fatal('die', …, "File … had an error")` (Package.pm:2338). A Fatal in a build
/// hook (a `fontTest`) stops the build, which keeps the document built so far with its one Warning. A digestion Fatal
/// in the body keeps the text before it (`rhai-bindings/digest_fatal_keeps_text_before.tex`, OD #251); one in the
/// preamble leaves no document.
type FatalRow<'a> = (
  &'a str,
  &'a [(&'a str, &'a str)],
  &'a str,
  &'a [&'a str],
  usize,
  usize,
  &'a [&'a str],
);

// A script's Fatal is `Fatal:<cat>:<obj>`, Perl's (Error.pm:271); W3RD moved it off `Fatal:Internal:Unexpected`.
// ODR10: a register getter's and a `fontTest`'s Fatal in `set_node` stop the next step (OD #1028; repros
// rhai-bindings/register_getter_fatal_stops.tex, fonttest_fatal_closed_by_set_node.tex).
#[test]
fn a_rhai_fatal_is_logged_once() {
  let rows: &[FatalRow] = &[
    (
      "top level",
      &[(
        "wftop.sty.rhai",
        r#"Fatal("unexpected", "Internal", "wftop requires something"); DefMacro("\\wftopmacro", "OK");"#,
      )],
      "Before \\wftopmacro\\ after.",
      &["Fatal:unexpected:Internal wftop requires something"],
      0,
      0,
      &[],
    ),
    (
      "macro body",
      &[(
        "wftop.sty.rhai",
        r#"DefMacro("\\wftopmacro", || { Fatal("unexpected", "Internal", "wfbody gives up"); "X" });"#,
      )],
      "Before \\wftopmacro\\ after.",
      &["Fatal:unexpected:Internal wfbody gives up"],
      0,
      0,
      &["<p>Before </p>"],
    ),
    (
      "Error() past MAX_ERRORS",
      &[(
        "wftop.sty.rhai",
        r#"for i in 0..120 { Error("wf", "many", "wfmany " + i); }"#,
      )],
      "Body.",
      &["Too many errors (> 100)!"],
      0,
      0,
      &[],
    ),
    (
      "a binding another binding loads",
      &[
        (
          "wftop.sty.rhai",
          r#"RequirePackage("wfinner"); DefMacro("\\wftopmacro", "OK");"#,
        ),
        (
          "wfinner.sty.rhai",
          r#"Fatal("unexpected", "Internal", "wfinner requires something");"#,
        ),
      ],
      "Before \\wftopmacro\\ after.",
      &["Fatal:unexpected:Internal wfinner requires something"],
      0,
      0,
      &[],
    ),
    (
      "a caught Fatal, then a plain throw in another body",
      &[(
        "wftop.sty.rhai",
        r#"DefMacro("\\wfa", || { try { Fatal("unexpected", "Internal", "wfa caught one"); } catch (e) { } "A" });
           DefMacro("\\wfb", || { throw "wfb plain trouble"; "B" });"#,
      )],
      "Before \\wfa\\ middle \\wfb\\ after.",
      &["Fatal:unexpected:Internal wfa caught one"],
      1,
      0,
      &["<p>Before A middle  after.</p>"],
    ),
    (
      "a caught Fatal, then a throw in an afterDigest hook",
      &[(
        "wftop.sty.rhai",
        r#"DefMacro("\\wfa", || { try { Fatal("unexpected", "Internal", "wfa gives up"); } catch (e) { } "A" });
           DefConstructor("\\wfc", "<ltx:text class=\"wfc\">C</ltx:text>", #{ afterDigest: || { throw "wfc hook trouble"; } });"#,
      )],
      "Before \\wfa\\ middle \\wfc\\ after.",
      &["Fatal:unexpected:Internal wfa gives up"],
      1,
      0,
      &[r#"<p>Before A middle <text class="wfc">C</text> after.</p>"#],
    ),
    (
      "a caught Fatal, then a plain throw at a later binding's top level",
      &[
        (
          "wftop.sty.rhai",
          r#"try { Fatal("unexpected", "Internal", "wftop caught one"); } catch (e) { }
             DefMacro("\\wftopmacro", "OK"); RequirePackage("wfinner");"#,
        ),
        ("wfinner.sty.rhai", r#"throw "wfinner plain trouble";"#),
      ],
      "Before \\wftopmacro\\ after.",
      &[
        "Fatal:unexpected:Internal wftop caught one",
        "wfinner plain trouble; the rest of the binding is skipped",
      ],
      0,
      0,
      &[],
    ),
    (
      "a ligature fontTest",
      &[(
        "wftop.sty.rhai",
        r#"DefLigature("qq", "Q", #{ fontTest: |font| { Fatal("unexpected", "Internal", "wflig test gives up"); true } });"#,
      )],
      "Before qq after.\\par Second paragraph.",
      &["Fatal:unexpected:Internal wflig test gives up"],
      0,
      1,
      &["<p>Before qq after.</p>"],
    ),
    (
      "a ligature fontTest, the text closed by set_node",
      &[(
        "wftop.sty.rhai",
        r#"DefLigature("qq", "Q", #{ fontTest: |font| { if font.getSeries() == "bold" { Fatal("unexpected", "Internal", "wflig bold gives up"); } true } });"#,
      )],
      "Plain qq. {\\bfseries Before qq\\footnote{\\mdseries Note qq.}} after qq.\\par Second qq.",
      &["Fatal:unexpected:Internal wflig bold gives up"],
      0,
      1,
      &[
        r#"<p>Plain Q. <text font="bold">Before qq<note mark="1" role="footnote" xml:id="footnote1"/></text></p>"#,
      ],
    ),
    (
      "a caught Fatal in a ligature fontTest",
      &[(
        "wftop.sty.rhai",
        r#"DefLigature("qq", "Q", #{ fontTest: |font| { try { Fatal("unexpected", "Internal", "wflig caught one"); } catch (e) { } true } });"#,
      )],
      "Before qq after.\\par Second qq.",
      &["Fatal:unexpected:Internal wflig caught one"],
      0,
      0,
      &["<p>Before Q after.</p>", "<p>Second Q.</p>"],
    ),
    (
      "a register setter",
      &[(
        "wftop.sty.rhai",
        r#"DefRegister("\\wfreg", Dimension("0pt"), #{ setter: |value, scope| { Fatal("unexpected", "Internal", "wfset gives up"); } });"#,
      )],
      "Before \\wfreg=5pt after.",
      &["Fatal:unexpected:Internal wfset gives up"],
      0,
      0,
      &["<p>Before </p>"],
    ),
    (
      "a caught Fatal in a register setter",
      &[(
        "wftop.sty.rhai",
        r#"DefRegister("\\wfreg", Dimension("0pt"), #{ setter: |value, scope| { try { Fatal("unexpected", "Internal", "wfset caught one"); } catch (e) { } } });"#,
      )],
      "Before \\wfreg=5pt after.",
      &["Fatal:unexpected:Internal wfset caught one"],
      0,
      0,
      &["<p>Before after.</p>"],
    ),
    (
      "a register getter",
      &[(
        "wftop.sty.rhai",
        r#"DefRegister("\\wfreg", Dimension("0pt"), #{ getter: || { Fatal("unexpected", "Internal", "wfget gives up"); Dimension("1pt") } });"#,
      )],
      "Before \\the\\wfreg\\ after.\\par Second paragraph.",
      &["Fatal:unexpected:Internal wfget gives up"],
      0,
      0,
      &["<p>Before </p>"],
    ),
    (
      "a caught Fatal in a register getter",
      &[(
        "wftop.sty.rhai",
        r#"DefRegister("\\wfreg", Dimension("0pt"), #{ getter: || { try { Fatal("unexpected", "Internal", "wfget caught one"); } catch (e) { } Dimension("1pt") } });"#,
      )],
      "Before \\the\\wfreg\\ after.\\par Second paragraph.",
      &["Fatal:unexpected:Internal wfget caught one"],
      0,
      0,
      &["<p>Before 1.0pt after.</p>", "<p>Second paragraph.</p>"],
    ),
    (
      // (the stashed Fatal is printed once though another is logged before its raise: 3 lines on 71745e52eed)
      "a register getter, then a caught Fatal in another before the raise",
      &[(
        "wftop.sty.rhai",
        r#"DefRegister("\\wfa", Dimension("0pt"), #{ getter: || { Fatal("unexpected", "Internal", "wfa gives up"); Dimension("1pt") } });
DefRegister("\\wfb", Dimension("0pt"), #{ getter: || { try { Fatal("unexpected", "Internal", "wfb caught one"); } catch (e) { } Dimension("2pt") } });"#,
      )],
      "Before \\edef\\x{\\the\\wfa\\the\\wfb}\\x\\ after.\\par Second paragraph.",
      &[
        "Fatal:unexpected:Internal wfa gives up",
        "Fatal:unexpected:Internal wfb caught one",
      ],
      0,
      0,
      &["<p>Before </p>"],
    ),
  ];
  let mut failures = Vec::new();
  for (name, files, body, messages, want_contained, want_warnings, paras) in rows {
    let tex = format!(
      "\\documentclass{{article}}\\usepackage{{wftop}}\\begin{{document}}{body}\\end{{document}}"
    );
    let (log, xml, _, code) = latexml::util::test::convert_files_with_status(&tex, files, None);
    let fatals: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
    let opening = |prefix: &str| log.lines().filter(|l| l.starts_with(prefix)).count();
    let (contained, warnings) = (opening("Error:script:"), opening("Warning:"));
    let found = latexml::util::test::xml_elements(&xml, "p", &[]);
    let want: Vec<String> = paras
      .iter()
      .map(|p| latexml::util::test::normalize_markup(p))
      .collect();
    if fatals.len() != messages.len()
      || fatals
        .iter()
        .zip(messages.iter())
        .any(|(l, m)| !l.contains(m))
      || code != 3
      || contained != *want_contained
      || warnings != *want_warnings
      || found != want
    {
      failures.push(format!(
        "{name}: {} Fatal: lines (want those naming {messages:?}), status {code}, {contained} contained \
         Error:script: lines (want {want_contained}), {warnings} Warning: lines (want {want_warnings}), \
         paragraphs {found:#?} (want {want:#?}); fatals={fatals:#?}\n{xml}\n{log}",
        fatals.len(),
      ));
    }
  }
  // A Fatal in the rewrites ends them and keeps the document, which is post-processed with no further diagnostic, as
  // Perl's rescued one (LaTeXML.pm:277-283; rhai-bindings/rewrite_fatal_keeps_the_document.tex): post ran in the
  // conversion's thread. (row name, the binding, the Fatal's message, every `<p>` of the page, whole)
  let rewrite_rows: &[(&str, &str, &str, &str)] = &[
    (
      // (on 71745e52eed post raised the getter's stashed Fatal and stopped: the page held the core XML)
      "a register getter in a rewrite",
      r#"DefRegister("\\wfa", Dimension("0pt"), #{ getter: || { Fatal("unexpected", "Internal", "wfa gives up"); Dimension("1pt") } });
DefRewrite(#{ select: "descendant-or-self::ltx:text[@class='victim']" }, |document, nodes| {
  document.openElement("ltx:text"); document.absorbString("[" + ToString(LookupRegister("\\wfa")) + "]"); document.closeElement("ltx:text");
});"#,
      "wfa gives up",
      r#"<p class="ltx_p">Before [] after.</p>"#,
    ),
    (
      // (on 71745e52eed the absorb raised the stash in the rule, and the document was lost to `Error:document:convert`)
      "a register getter in a rewrite, then an absorb",
      r#"DefRegister("\\wfa", Dimension("0pt"), #{ getter: || { Fatal("unexpected", "Internal", "wfa gives up"); Dimension("1pt") } });
DefRewrite(#{ select: "descendant-or-self::ltx:text[@class='victim']" }, |document, nodes| {
  let v = ToString(LookupRegister("\\wfa")); document.absorb(Tokenize("[x]"));
});"#,
      "wfa gives up",
      r#"<p class="ltx_p">Before  after.</p>"#,
    ),
    (
      // (on 23ce8bc3c25 too: the document lost to `Error:document:convert`)
      "a rewrite's own Fatal",
      r#"DefRewrite(#{ select: "descendant-or-self::ltx:text[@class='victim']" }, |document, nodes| {
  Fatal("unexpected", "Internal", "rewrite gives up");
});"#,
      "rewrite gives up",
      r#"<p class="ltx_p">Before  after.</p>"#,
    ),
  ];
  for (name, rhai, message, middle) in rewrite_rows {
    let rhai = format!(
      "DefConstructor(\"\\\\rwv{{}}\", \"<ltx:text class=\\\"victim\\\">#1</ltx:text>\");\n{rhai}"
    );
    let tex = "\\documentclass{article}\\usepackage{wftop}\\begin{document}First paragraph.\n\nBefore \\rwv{v} \
               after.\n\nSecond paragraph.\\end{document}";
    let files: &[(&str, &[u8])] = &[("wftop.sty.rhai", rhai.as_bytes())];
    let (log, _xml, (html, post_log, code)) =
      latexml::util::test::convert_bytes_files_then(tex.as_bytes(), files, None, |xml, _| {
        let opts = latexml::post::PostOptions {
          pmml: true,
          stylesheet: latexml::post::default_stylesheet(Some("html5")),
          is_html: Some(true),
          default_resources: false,
          graphicimages: false,
          ..latexml::post::PostOptions::default()
        };
        let post = latexml::post::run_post_processing_logged(xml, &opts);
        (post.html, post.log, post.status_code)
      });
    let log = format!("{log}{post_log}");
    let fatals: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
    let errors = log.lines().filter(|l| l.starts_with("Error:")).count();
    let found = latexml::util::test::xml_elements(&html, "p", &[]);
    let want: Vec<String> = [
      r#"<p class="ltx_p">First paragraph.</p>"#,
      middle,
      r#"<p class="ltx_p">Second paragraph.</p>"#,
    ]
    .iter()
    .map(|p| latexml::util::test::normalize_markup(p))
    .collect();
    if fatals.len() != 1
      || !fatals[0].contains(message)
      || errors != 0
      || code != 3
      || log.contains("stopped")
      || found != want
    {
      failures.push(format!(
        "{name}: {} Fatal: lines (want 1 naming {message:?}), {errors} Error: lines, status {code}, paragraphs \
         {found:#?} (want {want:#?})\n{html}\n{log}",
        fatals.len(),
      ));
    }
  }
  assert!(failures.is_empty(), "{failures:#?}");
}

/// An example's rows: tag, a finding attribute, the whole element.
type ExampleRows = &'static [(&'static str, &'static str, &'static str)];

/// Each worked example under `docs/examples/` (a `<name>.tex` beside its `<name>.sty.rhai`), with every paragraph (or
/// note) of its output as a whole element: its tag, an attribute that finds it, the element.
const DOCS_EXAMPLES: &[(&str, ExampleRows)] = &[
  ("constructors", &[
    (
      "para",
      r#"xml:id="p1""#,
      r#"<para xml:id="p1"><p>A <text class="term">lemma</text>.</p></para>"#,
    ),
    (
      "para",
      r#"xml:id="p2""#,
      r#"<para xml:id="p2"><p><text class="aside">note</text></p></para>"#,
    ),
    (
      "para",
      r#"xml:id="p3""#,
      r#"<para xml:id="p3"><p>The <text class="k-x">x</text>.</p></para>"#,
    ),
    (
      "para",
      r#"xml:id="p4""#,
      r#"<para xml:id="p4"><block class="boxed"><p>inside</p></block></para>"#,
    ),
  ]),
  ("macros", &[(
    "para",
    r#"xml:id="p1""#,
    r#"<para xml:id="p1"><p>ba <text font="bold">x</text> Hello, World! Hi, you! (1,2) no yes</p></para>"#,
  )]),
  ("registers", &[(
    "para",
    r#"xml:id="p1""#,
    r#"<para xml:id="p1"><p>3.0pt 1.0pt plus 2.0fil 6.0pt wide 2</p></para>"#,
  )]),
  ("sample", &[
    (
      "para",
      r#"xml:id="p1""#,
      r#"<para xml:id="p1"><p>abab Hello, World! <text font="italic">it</text> <text class="rhai">t</text> <text framed="rectangle">b</text> <text class="note">[N]</text></p></para>"#,
    ),
    (
      "para",
      r#"xml:id="p2""#,
      r#"<para xml:id="p2"><p>v <text class="exhibit" lang="exhibit" xml:id="exhibit1">one</text> (en)body R(o:a) k/2 [<text class="hooked">h</text>]</p></para>"#,
    ),
    (
      "note",
      r#"role="footnote""#,
      r#"<note mark="m" role="footnote">text</note>"#,
    ),
    (
      "para",
      r#"xml:id="p3""#,
      r#"<para xml:id="p3"><p><Math mode="inline" tex="a:=b" text="a assign b" xml:id="p3.m1"><XMath><XMApp><XMTok name="assign" role="RELOP">≔</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math> <Math mode="inline" tex="\exsum x" text="sum@(x)" xml:id="p3.m2"><XMath><XMApp><XMTok meaning="sum" name="exsum" role="SUMOP">∑</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMath></Math> é</p></para>"#,
    ),
    (
      "para",
      r#"xml:id="p4""#,
      r#"<para xml:id="p4"><quote class="rhai"><p>q</p></quote><note class="who" role="biography">bio</note></para>"#,
    ),
  ]),
];

/// Every worked example under `docs/examples/` converts with no Error or Warning, and each paragraph of its XML is
/// [`DOCS_EXAMPLES`]'s whole element, so the documented examples cannot rot.
#[test]
fn docs_examples_convert_clean() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples");
  let mut texs: Vec<String> = std::fs::read_dir(&dir)
    .expect("docs/examples")
    .flatten()
    .map(|e| e.path())
    .filter(|p| p.extension().is_some_and(|e| e == "tex"))
    .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
    .collect();
  texs.sort();
  let names: Vec<&str> = DOCS_EXAMPLES.iter().map(|(name, _)| *name).collect();
  assert_eq!(texs, names, "every example has its rows in DOCS_EXAMPLES");
  for (name, elements) in DOCS_EXAMPLES {
    let tex = std::fs::read_to_string(dir.join(format!("{name}.tex"))).unwrap();
    let rhai_name = format!("{name}.sty.rhai");
    let rhai = std::fs::read_to_string(dir.join(&rhai_name)).expect("the example's binding");
    let (log, xml) = latexml::util::test::convert_files_with(&tex, &[(&rhai_name, &rhai)], None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}\n{log}"
    );
    let paras = elements.iter().filter(|(tag, ..)| *tag == "para").count();
    assert_eq!(
      xml.matches("<para ").count(),
      paras,
      "{name}: a row per paragraph\n{xml}"
    );
    for (tag, attr, element) in *elements {
      assert_element(&xml, tag, &[attr], element);
    }
  }
}

/// The Package.pm calls the cheat sheet added, by their effect in a conversion (revCHEAT3): `DefAutoload`'s trigger
/// loads its file (a `.sty`, an `.sty.ltxml`, a `.cls`, a `.pool`; a bare name Warns), `DefMathI`/`DefEnvironmentI` build their markup, a
/// `DisableKeyVal` key is ignored at use, `Deprecated` Warns once, `DocType`'s three-argument form Warns, and a non-token
/// `afterAssignment`, `LoadFormat` and a key `CheckOptions`' hash refuses are Errors with the conversion going on.
#[test]
fn package_pm_calls_take_effect_in_a_conversion() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let binding = r#"
    DefAutoload("gfoo", "lxpmauto.sty");
    DefAutoload("\\gqux", "lxpmqux.sty.ltxml");
    DefAutoload("gbar", "lxpmbar");
    DefAutoload("gcls", "lxpmcls.cls");
    DefAutoload("gpool", "lxpmpool.pool.ltxml");
    DefMathI("\\gm", "{}", "\\sqrt{#1}");
    DefEnvironmentI("genv", "{}", "<ltx:para class='g'><ltx:p>#1</ltx:p>#body</ltx:para>");
    RawTeX("\\RequirePackage{keyval}\\define@key{gfam}{gon}{[on:#1]}\\define@key{gfam}{goff}{[off:#1]}");
    DisableKeyVal("KV", "gfam", "goff");
    Deprecated("gold", "0.8", "use gnew");
    Deprecated("gold", "0.8", "use gnew");
    DocType("song", "-//NIST LaTeXML//LaTeXML Poem", "ns1.dtd");
    DefMacro("\\gaa", || { AssignValue("afterAssignment", "Q", "global"); AfterAssignment(); "" });
    LoadFormat("plain");
    CheckOptions("gop", #{a: true, b: false}, #{a: 1, b: 2});
  "#;
  let files = [
    ("lxpm.sty.rhai", binding),
    ("lxpmauto.sty.rhai", r#"DefMacro("\\gfoo", "AUTOLOADED");"#),
    ("lxpmqux.sty.rhai", r#"DefMacro("\\gqux", "QUXLOADED");"#),
    ("lxpmcls.cls.rhai", r#"DefMacro("\\gcls", "CLSLOADED");"#),
    (
      "lxpmpool.pool.rhai",
      r#"DefMacro("\\gpool", "POOLLOADED");"#,
    ),
  ];
  let tex = "\\documentclass{article}\\usepackage{lxpm}\\begin{document}\n\
             A \\gfoo{} B \\gqux{} \\gcls{} \\gpool{} C $\\gm{x}$ \\setkeys{gfam}{gon=1,goff=2}\\gaa D\n\n\
             \\begin{genv}{T}body\\end{genv}\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &files, None);
  let lines =
    |prefix: &str| -> Vec<&str> { log.lines().filter(|l| l.starts_with(prefix)).collect() };
  assert_eq!(
    lines("Warning:"),
    [
      "Warning:unexpected:lxpmbar Don't know how to autoload \\gbar from lxpmbar",
      "Warning:deprecated:gold gold is deprecated (as of 0.8)",
      "Warning:unexpected:DocType DocType(song, …): no DTD is read (RelaxNG only); its namespaces are registered",
      "Warning:undefined:keyval `goff' has been disabled. ",
    ],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (3, 4), "{log}");
  for error in [
    "Error:unexpected:LoadFormat LoadFormat(plain): the format is chosen with the dump, before any binding loads",
    "Error:misdefined:gop gop does not accept options:b",
    "Error:unexpected:afterAssignment the saved \\afterassignment is not a token: ",
  ] {
    assert!(log.lines().any(|l| l.starts_with(error)), "{error}\n{log}");
  }
  // Perl's XMDual of `\sqrt{#1}` collapses to the application, its meaning the presentation's (Perl 0.8.8 the same).
  assert_element(
    &xml,
    "p",
    &[],
    r#"<p>A AUTOLOADED B QUXLOADED CLSLOADED POOLLOADED C <Math mode="inline" tex="\gm{x}" text="gm@(x)" xml:id="p1.m1"><XMath><XMApp>
       <XMTok meaning="square-root" name="gm" role="UNKNOWN"/><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp>
       </XMath></Math> [on:1]D</p>"#,
  );
  assert_element(
    &xml,
    "para",
    &[r#"class="g""#],
    r#"<para class="g" xml:id="p2"><p>T</p><p>body</p></para>"#,
  );
}

/// A binding's diagnostic names its `.rhai` file once, in a script author's terms (RHAIDIAG): one record per failure
/// in the `script` category (a load failure's object is the file), Rhai's types as `string`/`int`, the first locator
/// the `.rhai` line and column, the second the TeX site; a `Fatal()` with one space and both locators; an external
/// `Command` and a deprecated alias each named once. Rows: (name, the binding, the body, the record's first line, the
/// `.rhai` locator's tail, the TeX locator, (Error:, Fatal:, Warning:) lines, a text the document keeps).
#[test]
fn a_rhai_diagnostic_names_its_binding_file() {
  type DiagRow<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    (usize, usize, usize),
    &'a str,
  );
  let program = if cfg!(windows) { "cmd" } else { "true" };
  let command =
    format!(r#"DefMacro("\\dgrun", || {{ let out = Command("{program}").output(); "ran" }});"#);
  let info = format!("Info:script:Command running the external program '{program}'");
  // The record locates the `.output()` call, whose column follows the program name's length.
  let output_at = format!(
    "/dg.sty.rhai; line 1 col {}",
    command.find("output").unwrap() + 1
  );
  let rows: &[DiagRow] = &[
    (
      "a misspelled call at load: the statements before it stand, the rest is skipped",
      "DefMacro(\"\\\\dgA\", \"A\");\nDefMacr(\"\\\\dgT\", \"x\");\nDefMacro(\"\\\\dgB\", \"B\");",
      "X\\dgA{} Y",
      "Error:script:dg.sty.rhai Function not found: DefMacr (string, string); the rest of the binding is skipped",
      "/dg.sty.rhai; line 2 col 1",
      "\tat t.tex; line 1 col 45 - line 1 col 45",
      (1, 0, 0),
      "XA Y",
    ),
    (
      "a wrong argument type at load",
      "DefMacro(\"\\\\dgA\", \"A\");\nNewCounter(42);",
      "X\\dgA{} Y",
      "Error:script:dg.sty.rhai Function not found: NewCounter (int); the rest of the binding is skipped",
      "/dg.sty.rhai; line 2 col 1",
      "\tat t.tex; line 1 col 45 - line 1 col 45",
      (1, 0, 0),
      "XA Y",
    ),
    (
      "a syntax error: nothing loads",
      // No trailing newline after `;`: rhai <=1.27 reports EOF at the end of input and rhai 1.28+ at the previous
      // token's end (`insertion_position`), which coincide at line 2 col 35.
      "DefMacro(\"\\\\dgA\", \"A\");\nDefMacro(\"\\\\dgB\", |gullet| { \"x\" ;",
      "X Y",
      "Error:script:dg.sty.rhai Syntax error: Expecting '}' to terminate this block; the binding is not loaded",
      "/dg.sty.rhai; line 2 col 35",
      "\tat t.tex; line 1 col 45 - line 1 col 45",
      (1, 0, 0),
      "X Y",
    ),
    (
      "a body's runtime error, contained",
      "DefMacro(\"\\\\dgA\", \"A\");\nDefMacro(\"\\\\boom\", |gullet| {\n  throw \"kaboom\";\n});",
      "X \\boom{} Y\\dgA",
      "Error:script:macro \\boom Runtime error: kaboom",
      "/dg.sty.rhai; line 3 col 3",
      "\tat t.tex; line 1 col 62 - line 1 col 62",
      (1, 0, 0),
      "X  YA",
    ),
    (
      "a body's Fatal()",
      "DefPrimitive(\"\\\\die\", |stomach| {\n  Fatal(\"mycat\", \"myobj\", \"deliberate fatal\");\n});",
      "X \\die{} after",
      "Fatal:mycat:myobj deliberate fatal",
      "/dg.sty.rhai; line 2 col 3",
      "\tat t.tex; line 1 col 61 - line 1 col 61",
      (0, 1, 0),
      "",
    ),
    (
      "an external command",
      &command,
      "X \\dgrun{} Y",
      &info,
      &output_at,
      "\tat t.tex; line 1 col 63 - line 1 col 63",
      (0, 0, 0),
      "X ran Y",
    ),
    (
      "a script's Error(), located as its Fatal() (RHAIPOL)",
      "DefPrimitive(\"\\\\dgE\", |stomach| {\n  Error(\"mycat\", \"myobj\", \"my error\");\n  return;\n});",
      "X \\dgE{} Y",
      "Error:mycat:myobj my error",
      "/dg.sty.rhai; line 2 col 3",
      "\tat t.tex; line 1 col 61 - line 1 col 61",
      (1, 0, 0),
      "X  Y",
    ),
    (
      "a script's Warn()",
      "DefPrimitive(\"\\\\dgW\", |stomach| {\n  Warn(\"mycat\", \"myobj\", \"my warning\");\n  return;\n});",
      "X \\dgW{} Y",
      "Warning:mycat:myobj my warning",
      "/dg.sty.rhai; line 2 col 3",
      "\tat t.tex; line 1 col 61 - line 1 col 61",
      (0, 0, 1),
      "X  Y",
    ),
    (
      "a script's Info()",
      "DefPrimitive(\"\\\\dgI\", |stomach| {\n  Info(\"mycat\", \"myobj\", \"my note\");\n  return;\n});",
      "X \\dgI{} Y",
      "Info:mycat:myobj my note",
      "/dg.sty.rhai; line 2 col 3",
      "\tat t.tex; line 1 col 61 - line 1 col 61",
      (0, 0, 0),
      "X  Y",
    ),
    (
      "a deprecated alias: the file, its call's line unknown",
      "assign_value(\"dgzero\", \"1\");",
      "X Y",
      "Warning:deprecated:assign_value assign_value is deprecated; use AssignValue(key, value, \"local\")",
      "/dg.sty.rhai",
      "\tat t.tex; line 1 col 45 - line 1 col 45",
      (0, 0, 1),
      "X Y",
    ),
  ];
  let mut failures = Vec::new();
  for (name, rhai, body, first, rhai_at, tex_at, (errors, fatals, warnings), kept) in rows {
    let tex = format!(
      "\\documentclass{{article}}\\usepackage{{dg}}\\begin{{document}}{body}\\end{{document}}"
    );
    let (log, xml, ..) =
      latexml::util::test::convert_files_with_status(&tex, &[("dg.sty.rhai", rhai)], None);
    let lines: Vec<&str> = log.lines().collect();
    let count = |prefix: &str| lines.iter().filter(|l| l.starts_with(prefix)).count();
    let at = lines.iter().position(|l| l == first);
    let located = at.is_some_and(|i| {
      lines
        .get(i + 1)
        .is_some_and(|l| l.starts_with("\tat ") && l.ends_with(rhai_at))
        && lines.get(i + 2) == Some(tex_at)
    });
    let seen = (count("Error:"), count("Fatal:"), count("Warning:"));
    if count(first) != 1 || !located || seen != (*errors, *fatals, *warnings) || !xml.contains(kept)
    {
      failures.push(format!(
        "{name}: {} records {first:?} (want 1), located {located}, (E, F, W) {seen:?} (want {:?}), keeps {kept:?}: \
         {}\n{xml}\n{log}",
        count(first),
        (errors, fatals, warnings),
        xml.contains(kept)
      ));
    }
  }
  assert!(failures.is_empty(), "{failures:#?}");
}

/// A failure inside script functions names each call it passed through, innermost first, after the two locators
/// (RHAIPOL): the record is the innermost error, then `in call to function 'helper'` at its call in `outer`, then
/// `outer` at its call in the body.
#[test]
fn a_rhai_failure_names_its_function_calls() {
  use latexml::util::test::{error_count, warning_count};
  let rhai = "fn helper(x) {\n  x.nope()\n}\nfn outer(x) {\n  helper(x)\n}\n\
              DefPrimitive(\"\\\\dgN\", |stomach| {\n  outer(1);\n  return;\n});";
  let tex = "\\documentclass{article}\\usepackage{dg}\\begin{document}X \\dgN{} Y\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("dg.sty.rhai", rhai)], None);
  let lines: Vec<&str> = log.lines().collect();
  let at = lines
    .iter()
    .position(|l| *l == "Error:script:primitive \\dgN Function not found: nope (int)")
    .unwrap_or_else(|| panic!("{log}"));
  assert!(
    lines[at + 1].starts_with("\tat ") && lines[at + 1].ends_with("/dg.sty.rhai; line 2 col 5"),
    "{log}"
  );
  assert_eq!(
    lines[at + 2..at + 5],
    [
      "\tat t.tex; line 1 col 61 - line 1 col 61",
      "\tin call to function 'helper' (line 5, position 3)",
      "\tin call to function 'outer' (line 8, position 3)",
    ],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(xml.contains("<p>X  Y</p>"), "{xml}");
}

/// A `--preload`ed binding that fails is logged as any other Error (RHAIPOL): the record is in the conversion's log,
/// located in its `.rhai` file and in no TeX source (no mouth is open yet, Perl's Error.pm:623), and what loaded
/// before the failure stands.
#[test]
fn a_failing_preloaded_binding_is_logged() {
  use latexml::util::test::{error_count, warning_count};
  // (the preload by its path, as `--preload=<dir>/pbad.sty`: the session loads it before the job's directory is known)
  let dir = tempfile::tempdir().expect("tempdir");
  let rhai = "DefMacro(\"\\\\okmac\", \"ok\");\nlet x = undefined_fn(3);";
  std::fs::write(dir.path().join("pbad.sty.rhai"), rhai).expect("write the binding");
  let preload = dir.path().join("pbad.sty").to_string_lossy().into_owned();
  let tex = "\\documentclass{article}\\begin{document}Hello \\okmac.\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[], Some(&preload));
  let lines: Vec<&str> = log.lines().collect();
  let at = lines
    .iter()
    .position(|l| {
      *l == "Error:script:pbad.sty.rhai Function not found: undefined_fn (int); the rest of the binding is skipped"
    })
    .unwrap_or_else(|| panic!("{log}"));
  assert!(
    // (the locator spells the preload as it was given, `dir.path().join(..)`, with the host's separator)
    lines[at + 1].starts_with("\tat ")
      && lines[at + 1].ends_with(&format!(
        "{}pbad.sty.rhai; line 2 col 9",
        std::path::MAIN_SEPARATOR
      )),
    "{log}"
  );
  assert!(!lines[at + 2].starts_with("\tat "), "{log}");
  assert!(!log.contains("locator.rs"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(xml.contains("<p>Hello ok.</p>"), "{xml}");
}

/// A session's messages logged where no mouth reads a source (`--preload=ar5iv.sty`, as the cortex fleet runs) have
/// no `at` line (Perl prints the sourceless mouth's own `String; line …` there, Gullet.pm:150-157; we omit it), never
/// `Locator::default`'s `locator.rs`;
/// the session block opens the log once, and a clean document stays clean (RHAIPOL review, probe ok5).
#[test]
fn a_preloaded_session_invents_no_locator() {
  use latexml::util::test::{error_count, warning_count};
  let tex =
    "\\documentclass{article}\\begin{document}\\section{Intro}Hello $x^2+y$ world.\\end{document}";
  let (log, xml, _, status) =
    latexml::util::test::convert_files_with_status(tex, &[], Some("ar5iv.sty"));
  assert!(!log.contains("locator.rs"), "{log}");
  assert_eq!(log.matches("Info:kpathsea:backend").count(), 1, "{log}");
  assert_eq!(
    (error_count(&log), warning_count(&log), status),
    (0, 0, 0),
    "{log}"
  );
  assert!(xml.contains("world.</p>"), "{xml}");
}

/// The cortex log mirror (the crash report's log, `exit_report::claim_task`) holds the session's log once: mirrored as
/// it was logged, not again when the conversion's log opens with it (RHAIPOL review). The session's line is a
/// `--preload`ed binding's `Info()`, unique to this test, as other tests' conversions may share the mirror. Unix only:
/// `logger.rs` writes the mirror only under `cfg(unix)` (cortex_worker is Unix-only).
#[cfg(unix)]
#[test]
fn the_log_mirror_holds_the_session_log_once() {
  let dir = tempfile::tempdir().expect("tempdir");
  let rhai = "Info(\"mirrorprobe\", \"session\", \"preloaded once\");";
  std::fs::write(dir.path().join("mprobe.sty.rhai"), rhai).expect("write the binding");
  let preload = dir.path().join("mprobe.sty").to_string_lossy().into_owned();
  let mirror = std::fs::File::create(dir.path().join("mirror.log")).expect("the mirror file");
  // The mirror is a `&'static File`, as cortex_worker's claim (a `static`) holds it.
  latexml_core::util::logger::set_log_mirror(Some(Box::leak(Box::new(mirror))), 1 << 30);
  let tex = "\\documentclass{article}\\begin{document}Hello.\\end{document}";
  let (log, _) = latexml::util::test::convert_files_with(tex, &[], Some(&preload));
  latexml_core::util::logger::set_log_mirror(None, 0);
  let mirrored = std::fs::read_to_string(dir.path().join("mirror.log")).expect("the mirror");
  assert_eq!(log.matches("Info:mirrorprobe:session").count(), 1, "{log}");
  assert_eq!(
    mirrored.matches("Info:mirrorprobe:session").count(),
    1,
    "{mirrored}"
  );
}

/// A parameter type's `beforeDigest`/`afterDigest` run for effect only, their value ignored (Parameter.pm:133-136),
/// unlike a definition's: a box is not inserted and a non-box is no Warning (RHAIPOL review, probe pt).
#[test]
fn a_parameter_types_hooks_run_for_effect_only() {
  use latexml::util::test::{error_count, warning_count};
  let rhai = r##"
DefParameterType("PTA", |gullet| gullet.readArg(), #{ afterDigest: |stomach| Digest("[ptafter]") });
DefParameterType("PTB", |gullet| gullet.readArg(), #{ beforeDigest: |stomach| 5, afterDigest: |stomach| 5 });
DefConstructor("\\pta PTA", "<ltx:text class=\"a\">#1</ltx:text>");
DefConstructor("\\ptb PTB", "<ltx:text class=\"b\">#1</ltx:text>");
"##;
  let tex = "\\documentclass{article}\\usepackage{pt}\\begin{document}A \\pta{x} B \\ptb{y} C.\\end{document}";
  let (log, xml, _, status) =
    latexml::util::test::convert_files_with_status(tex, &[("pt.sty.rhai", rhai)], None);
  assert_eq!(
    (error_count(&log), warning_count(&log), status),
    (0, 0, 0),
    "{log}"
  );
  assert!(
    xml.contains(r#"<p>A <text class="a">x</text> B <text class="b">y</text> C.</p>"#),
    "{xml}"
  );
}

/// Perl's hook bodies port 1:1 (RHAIPOL): the stomach's group, mode and paragraph methods (Stomach.pm:338-447,
/// :494-563), the boxes a digest hook returns kept after the whatsit or on the list (Primitive.pm:42-54,
/// Constructor.pm:114-122), and a `properties` map's closure values called with `($stomach, @args)` (Constructor.pm:
/// 101-104). The paragraphs are Perl 0.8.8's for the same binding in Perl (repro
/// rhai-bindings/stomach_methods_hook_boxes.tex).
#[test]
fn rhai_hooks_port_perls_stomach_methods_and_values() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let rhai = r##"
DefPrimitive("\\opengrp", |stomach| { stomach.bgroup(); return; });
DefPrimitive("\\closegrp", |stomach| { stomach.egroup(); return; });
DefPrimitive("\\startpara", |stomach| { stomach.enterHorizontal(); return; });
DefPrimitive("\\endpara", |stomach| { stomach.leaveHorizontal(); return; });
DefPrimitive("\\opensg", |stomach| { stomach.begingroup(); return; });
DefPrimitive("\\closesg", |stomach| { stomach.endgroup(); return; });
DefPrimitive("\\openhm", |stomach| { stomach.beginMode("restricted_horizontal"); return; });
DefPrimitive("\\closehm", |stomach| { stomach.endMode("restricted_horizontal"); return; });
DefConstructor("\\withpost{}", "<ltx:text class=\"w\">#1</ltx:text>", #{
  afterDigest: |stomach, whatsit| Digest("[after]")
});
DefPrimitive("\\pafter", |stomach| { return; }, #{ afterDigest: |stomach| Digest("[pafter]") });
DefPrimitive("\\pbefore", |stomach| { return; }, #{ beforeDigest: |stomach| Digest("[pbefore]") });
DefConstructor("\\pm{}", "<ltx:text class=\"#cls\">#1</ltx:text>", #{
  properties: #{ cls: |stomach, x| "c-" + ToString(x) }
});
"##;
  let tex = "\\documentclass{article}\\usepackage{hk}\\begin{document}\n\
             \\startpara{} kept space.\n\n\
             A \\opengrp\\bfseries bold\\closegrp{} plain.\n\n\
             Text\\endpara\\noindent next.\n\n\
             A \\opensg\\itshape it\\closesg{} up \\openhm\\slshape sl\\closehm{} end.\n\n\
             A \\withpost{w} B \\pafter C \\pbefore D.\n\n\
             A \\pm{x} B.\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("hk.sty.rhai", rhai)], None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, para) in [
    ("p1", r#"<para xml:id="p1"><p>kept space.</p></para>"#),
    (
      "p2",
      r#"<para xml:id="p2"><p>A <text font="bold">bold</text> plain.</p></para>"#,
    ),
    (
      "p3",
      r#"<para class="ltx_noindent" xml:id="p3"><p>Text</p><p>next.</p></para>"#,
    ),
    (
      "p4",
      r#"<para xml:id="p4"><p>A <text font="italic">it</text> up <text font="slanted">sl</text> end.</p></para>"#,
    ),
    (
      "p5",
      r#"<para xml:id="p5"><p>A <text class="w">w</text>[after] B [pafter]C [pbefore]D.</p></para>"#,
    ),
    (
      "p6",
      r#"<para xml:id="p6"><p>A <text class="c-x">x</text> B.</p></para>"#,
    ),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], para);
  }
}

/// #1034: `insertXML` right after text, where the insertion point is the open TEXT node. The text is closed and the
/// chunk goes into its element, as Perl's `appendTree` on `getElement` (Document.pm:2093, :98), with no model
/// check; it was lost with no message (an element of text only) or gave a NULL-pointer script error (an
/// element with element children). Siblings: bare text, a fragment of element, text, element, an element the model
/// does not admit in `<ltx:p>` (no Error), text absorbed inside an opened element. Twin: `openElement` first with a
/// declared prefix (its bare `ltx:text` unwrapped, as before). The empty `checked=""` is kept, on an xhtml element
/// (OXIDIZED_DESIGN_DIVERGENCES #1184; `insert_xml_keeps_empty_attributes_outside_the_ltx_namespace`).
#[test]
fn insert_xml_at_a_text_point_keeps_the_chunk() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let rhai = r##"
DefConstructor("\\rc", |document| { document.insertXML("<text xmlns=\"http://dlmf.nist.gov/LaTeXML\" class=\"x\">t3</text>"); });
DefConstructor("\\rb", |document| {
  let n = ParseXML("<rawhtml xmlns=\"http://dlmf.nist.gov/LaTeXML\"><input xmlns=\"http://www.w3.org/1999/xhtml\" type=\"checkbox\" checked=\"\"/></rawhtml>");
  document.insertXML(n);
});
DefConstructor("\\rt", |document| { document.insertXML("tx"); });
DefConstructor("\\rg", |document| {
  document.insertXML("<text xmlns=\"http://dlmf.nist.gov/LaTeXML\" class=\"y\">g1</text> mid <text xmlns=\"http://dlmf.nist.gov/LaTeXML\" class=\"z\">g2</text>");
});
DefConstructor("\\re", |document| {
  document.openElement("ltx:text");
  document.insertXML("<ltx:emph xmlns:ltx=\"http://dlmf.nist.gov/LaTeXML\">t5</ltx:emph>");
  document.closeElement("ltx:text");
});
DefConstructor("\\rh", |document| { document.insertXML("<span xmlns=\"http://www.w3.org/1999/xhtml\" class=\"h\">ph</span>"); });
DefConstructor("\\rj", |document| {
  document.openElement("ltx:text", #{ class: "j" });
  document.absorbString("j1 ");
  document.insertXML("<emph xmlns=\"http://dlmf.nist.gov/LaTeXML\">pj</emph>");
  document.closeElement("ltx:text");
});
"##;
  let tex = "\\documentclass{article}\\usepackage{rb}\\begin{document}\n\
             C \\rc{} D.\n\nB \\rb{} b.\n\nT \\rt{} t.\n\nE \\re{} e.\n\nG \\rg{} g.\n\n\
             H \\rh{} h.\n\nJ \\rj{} j.\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("rb.sty.rhai", rhai)], None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, para) in [
    (
      "p1",
      r#"<para xml:id="p1"><p>C <text class="x">t3</text> D.</p></para>"#,
    ),
    (
      "p2",
      r#"<para xml:id="p2"><p>B <rawhtml><xhtml:input type="checkbox" checked=""/></rawhtml> b.</p></para>"#,
    ),
    ("p3", r#"<para xml:id="p3"><p>T tx t.</p></para>"#),
    (
      "p4",
      r#"<para xml:id="p4"><p>E <emph>t5</emph> e.</p></para>"#,
    ),
    (
      "p5",
      r#"<para xml:id="p5"><p>G <text class="y">g1</text> mid <text class="z">g2</text> g.</p></para>"#,
    ),
    (
      "p6",
      r#"<para xml:id="p6"><p>H <xhtml:span class="h">ph</xhtml:span> h.</p></para>"#,
    ),
    (
      "p7",
      r#"<para xml:id="p7"><p>J <text class="j">j1 <emph>pj</emph></text> j.</p></para>"#,
    ),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], para);
  }
}

/// #1034 scope twin: at an ELEMENT point `insertXML` inserts in place, as before and as Perl's `appendTree` on
/// `getElement` (Document.pm:2093, :98): the model only warns (OD #1186), so no auto-open, no auto-close of the open
/// element and no "isn't allowed" Error. Rows: an xhtml element in `<ltx:text>`, a block `<ltx:p>` in `<ltx:text>`
/// followed by the script's `closeElement`, nested open elements, a fragment, and the point right after a closed
/// element.
#[test]
fn insert_xml_at_an_element_point_inserts_in_place() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let rhai = r##"
DefConstructor("\\pb", |document| {
  document.openElement("ltx:text", #{ class: "b" });
  document.insertXML("<span xmlns=\"http://www.w3.org/1999/xhtml\" class=\"h\">pb</span>");
  document.closeElement("ltx:text");
});
DefConstructor("\\pc", |document| {
  document.openElement("ltx:text", #{ class: "c" });
  document.insertXML("<p xmlns=\"http://dlmf.nist.gov/LaTeXML\">pc para</p>");
  document.closeElement("ltx:text");
});
DefConstructor("\\pd", |document| {
  document.openElement("ltx:text", #{ class: "d" });
  document.openElement("ltx:emph");
  document.insertXML("<span xmlns=\"http://www.w3.org/1999/xhtml\">pd</span>");
  document.closeElement("ltx:emph");
  document.closeElement("ltx:text");
});
DefConstructor("\\pe", |document| {
  document.openElement("ltx:text", #{ class: "e" });
  document.closeElement("ltx:text");
  document.insertXML("<emph xmlns=\"http://dlmf.nist.gov/LaTeXML\">pe</emph>");
});
DefConstructor("\\pf", |document| {
  document.openElement("ltx:text", #{ class: "f" });
  document.insertXML("f1 <emph xmlns=\"http://dlmf.nist.gov/LaTeXML\">f2</emph> f3");
  document.closeElement("ltx:text");
});
"##;
  let tex = "\\documentclass{article}\\usepackage{pe}\\begin{document}\n\
             B \\pb{} b.\n\nC \\pc{} c.\n\nD \\pd{} d.\n\nE \\pe{} e.\n\nF \\pf{} f.\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("pe.sty.rhai", rhai)], None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Warning:malformed:ltx:p <ltx:p> isn't allowed in <ltx:text>; inserted anyway"),
    "{log}"
  );
  for (id, para) in [
    (
      "p1",
      r#"<para xml:id="p1"><p>B <text class="b"><xhtml:span class="h">pb</xhtml:span></text> b.</p></para>"#,
    ),
    (
      "p2",
      r#"<para xml:id="p2"><p>C <text class="c"><p>pc para</p></text> c.</p></para>"#,
    ),
    (
      "p3",
      r#"<para xml:id="p3"><p>D <text class="d"><emph><xhtml:span>pd</xhtml:span></emph></text> d.</p></para>"#,
    ),
    (
      "p4",
      r#"<para xml:id="p4"><p>E <text class="e"/><emph>pe</emph> e.</p></para>"#,
    ),
    (
      "p5",
      r#"<para xml:id="p5"><p>F <text class="f">f1 <emph>f2</emph> f3</text> f.</p></para>"#,
    ),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], para);
  }
}

/// #1034: a chunk using a prefix it does not declare is refused with one `Error:malformed` and inserts nothing, as
/// Perl's parser dies (`Namespace prefix ltx on emph is not defined`); libxml2 reports it only as a namespace warning,
/// which left an element literally named `ltx:emph` in no namespace. On an element and on an attribute, through
/// `insertXML` and through `ParseXML`.
#[test]
fn insert_xml_refuses_an_undeclared_prefix() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let rhai = r##"
DefConstructor("\\ra", |document| {
  document.openElement("ltx:text");
  document.insertXML("<ltx:emph>t1</ltx:emph>");
  document.closeElement("ltx:text");
});
DefConstructor("\\rf", |document| {
  document.openElement("ltx:text");
  document.insertXML("<emph xmlns=\"http://dlmf.nist.gov/LaTeXML\" foo:bar=\"1\">t2</emph>");
  document.closeElement("ltx:text");
});
DefConstructor("\\rd", |document| {
  let n = ParseXML("<ltx:rawhtml><input xmlns=\"http://www.w3.org/1999/xhtml\" type=\"checkbox\"/></ltx:rawhtml>");
  document.insertXML(n);
});
"##;
  let tex = "\\documentclass{article}\\usepackage{rp}\\begin{document}\n\
             A \\ra{} a.\n\nF \\rf{} f.\n\nD \\rd{} d.\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("rp.sty.rhai", rhai)], None);
  assert_eq!((error_count(&log), warning_count(&log)), (3, 0), "{log}");
  assert_eq!(log.matches("Error:malformed:insertXML").count(), 2, "{log}");
  assert_eq!(log.matches("Error:malformed:ParseXML").count(), 1, "{log}");
  assert_eq!(log.matches("is not declared").count(), 3, "{log}");
  for (id, para) in [
    ("p1", r#"<para xml:id="p1"><p>A  a.</p></para>"#),
    ("p2", r#"<para xml:id="p2"><p>F  f.</p></para>"#),
    ("p3", r#"<para xml:id="p3"><p>D  d.</p></para>"#),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], para);
  }
}

/// #1034 (OXIDIZED_DESIGN_DIVERGENCES #1184): `insertXML` keeps a copied attribute's EMPTY value on an element outside
/// the ltx namespace, where it is data (HTML's `hidden=""`, `disabled=""`, `alt=""`), into the core XML and the HTML.
/// Perl's `setAttribute` drops every empty value (Document.pm:1381), which stays the rule for a copied ltx element
/// (`class=""` in the same chunk) and for a value a binding computes (`openElement` with `disabled: ""`).
/// Rows: the issue's rawhtml shape, a nested element (`td` in `tr` in `table`), a void element.
#[test]
fn insert_xml_keeps_empty_attributes_outside_the_ltx_namespace() {
  use latexml::util::test::{assert_element, error_count, warning_count};
  let rhai = r##"
DefConstructor("\\rk", |document| {
  let nodes = ParseXML("<emph xmlns=\"http://dlmf.nist.gov/LaTeXML\" class=\"\">e</emph><rawhtml xmlns=\"http://dlmf.nist.gov/LaTeXML\"><span xmlns=\"http://www.w3.org/1999/xhtml\" hidden=\"\" data-x=\"\" class=\"c\">t</span><input xmlns=\"http://www.w3.org/1999/xhtml\" disabled=\"\"/><table xmlns=\"http://www.w3.org/1999/xhtml\"><tr><td hidden=\"\">c</td></tr></table><img xmlns=\"http://www.w3.org/1999/xhtml\" src=\"i.png\" alt=\"\"/></rawhtml>");
  document.insertXML(nodes);
});
DefConstructor("\\ro", |document| {
  document.openElement("ltx:rawhtml");
  document.openElement("xhtml:input", #{ disabled: "", type: "text" });
  document.closeElement("xhtml:input");
  document.closeElement("ltx:rawhtml");
});
"##;
  let tex = "\\documentclass{article}\\usepackage{rk}\\begin{document}\n\
             K \\rk{} k.\n\nO \\ro{} o.\n\\end{document}";
  let (log, xml) = latexml::util::test::convert_files_with(tex, &[("rk.sty.rhai", rhai)], None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, para) in [
    (
      "p1",
      concat!(
        r#"<para xml:id="p1"><p>K <emph>e</emph><rawhtml><xhtml:span class="c" data-x="" hidden="">t</xhtml:span>"#,
        r#"<xhtml:input disabled=""/><xhtml:table><xhtml:tr><xhtml:td hidden="">c</xhtml:td></xhtml:tr></xhtml:table>"#,
        r#"<xhtml:img src="i.png" alt=""/></rawhtml> k.</p></para>"#
      ),
    ),
    (
      "p2",
      r#"<para xml:id="p2"><p>O <rawhtml><xhtml:input type="text"/></rawhtml> o.</p></para>"#,
    ),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], para);
  }
  // The HTML keeps them (`ltx:rawhtml` passes its content through); the HTML serializer writes `disabled=""` short.
  let html = latexml::post::run_post_processing(&xml, &latexml::post::PostOptions {
    stylesheet: latexml::post::default_stylesheet(Some("html5")),
    is_html: Some(true),
    default_resources: false,
    graphicimages: false,
    ..latexml::post::PostOptions::default()
  });
  for kept in [
    r#"<span class="c" data-x="" hidden="">t</span>"#,
    r#"<input disabled>"#,
    r#"<td hidden="">c</td>"#,
    r#"<img alt="" src="i.png">"#,
    r#"<input type="text">"#,
  ] {
    assert_eq!(html.matches(kept).count(), 1, "{kept}\n{html}");
  }
}
