//! Unit tests for the script-binding surface (real State, no Document).

use latexml_core::{
  gullet,
  state::{State, StateOptions, set_state},
};

use super::*;

/// Bootstrap enough engine to validate prototypes (`{}` etc. need the base
/// parameter-type registry). In a real conversion this is already loaded.
fn fresh_state() {
  set_state(State::new(StateOptions::default()));
  latexml_core::stomach::initialize_stomach();
  latexml_engine::base::load_definitions().expect("bootstrap base parameter types");
}

/// A hook's raw `setAttribute("xml:id", …)` runs no `record_id*`, yet the math parser's id index must know the element.
#[test]
fn set_attribute_tells_the_id_index() {
  use latexml_core::document::{
    Document,
    id_index::{IdLookup, find_by_id, top_of},
  };
  let mut document = Document::new();
  let parsed = libxml::parser::Parser::default()
    .parse_string("<XMath><XMTok>x</XMTok></XMath>")
    .expect("well-formed");
  document.document = parsed;
  let token = document
    .get_document()
    .get_root_element()
    .and_then(|root| root.get_first_element_child())
    .expect("the token");
  let _ids = document.index_ids();
  let mut scope = rhai::Scope::new();
  scope.push("n", NodeProxy(token.clone(), None));
  make_engine()
    .run_with_scope(&mut scope, r#"n.setAttribute("xml:id", "h.1");"#)
    .expect("the hook runs");
  assert_eq!(find_by_id(&top_of(&token), "h.1"), IdLookup::Found(token));
}

/// The Wave-A pool surface (state, Let/RawTeX, counters, token helpers):
/// every registration must round-trip through a real script execution.
#[test]
fn pool_surface_state_counters_tokens() {
  fresh_state();
  load_script(
    r##"
      AssignValue("ws:k", "v1");
      AssignValue("ws:str", LookupString("ws:k"), "global");

      RawTeX("\\def\\wsfoo{FOO}");
      Let("\\wsalias", "\\wsfoo");
      AssignValue("ws:def", if IsDefined("\\wsfoo") { "yes" } else { "no" }, "global");
      AssignValue("ws:alias", if IsDefined("\\wsalias") { "yes" } else { "no" }, "global");
      AssignValue("ws:xeq", if XEquals("\\wsalias", "\\wsfoo") { "eq" } else { "ne" }, "global");
      AssignValue("ws:expand", UnTeX(Expand(TokenizeInternal("\\wsfoo"))), "global");

      NewCounter("wsctr");
      StepCounter("wsctr");
      StepCounter("wsctr");
      AddToCounter("wsctr", 3);
      AssignValue("ws:cv", CounterValue("wsctr").to_string(), "global");
      let refmap = RefStepCounter("wsctr");
      AssignValue("ws:ref", if ("tags" in refmap) && ("id" in refmap) { "has" } else { "none" }, "global");
      ResetCounter("wsctr");
      AssignValue("ws:cv0", CounterValue("wsctr").to_string(), "global");

      AssignValue("ws:digest", ToString(DigestText("ab")), "global");

      AssignValue("ws:cat", LookupCatcode("a").to_string(), "global");
      AssignCatcode("~", 12);
      AssignValue("ws:cat2", LookupCatcode("~").to_string(), "global");
      AssignValue("ws:meaning", if LookupMeaning("\\wsfoo") == "" { "none" } else { "some" }, "global");
      let idmap = RefStepID("wsctr");
      AssignValue("ws:refid", if "id" in idmap { "has" } else { "none" }, "global");

      AssignMapping("wsmap", "alpha", "A1");
      AssignValue("ws:map", LookupMapping("wsmap", "alpha"), "global");
      AssignValue("ws:kv1", ToString(GetKeyVal("lang=rust, size={1, 2}", "size")), "global");
      let kvm = GetKeyVals("lang=rust, size={1, 2}");
      AssignValue("ws:kv2", ToString(kvm.lang), "global");
    "##,
  )
  .expect("wave-A surface script should load cleanly");
  assert_eq!(lookup_str("ws:str"), "v1", "AssignValue/LookupString");
  assert_eq!(lookup_str("ws:def"), "yes", "RawTeX \\def + IsDefined");
  assert_eq!(lookup_str("ws:alias"), "yes", "Let installs the alias");
  assert_eq!(lookup_str("ws:xeq"), "eq", "XEquals alias == \\wsfoo");
  assert_eq!(lookup_str("ws:expand"), "FOO", "Expand through the gullet");
  assert_eq!(lookup_str("ws:cv"), "5", "2 steps + 3 = 5");
  assert_eq!(
    lookup_str("ws:ref"),
    "has",
    "RefStepCounter returns tags+id"
  );
  assert_eq!(lookup_str("ws:cv0"), "0", "ResetCounter zeroes");
  assert_eq!(
    lookup_str("ws:digest"),
    "ab",
    "DigestText -> Digested handle"
  );
  assert_eq!(lookup_str("ws:cat"), "11", "letter catcode reads as 11");
  assert_eq!(lookup_str("ws:cat2"), "12", "AssignCatcode ~ -> OTHER");
  assert_eq!(
    lookup_str("ws:meaning"),
    "some",
    "LookupMeaning sees \\wsfoo"
  );
  assert_eq!(lookup_str("ws:refid"), "has", "RefStepID returns id");
  assert_eq!(lookup_str("ws:map"), "A1", "AssignMapping/LookupMapping");
  assert_eq!(lookup_str("ws:kv1"), "1, 2", "GetKeyVal brace-aware value");
  assert_eq!(lookup_str("ws:kv2"), "rust", "GetKeyVals map access");
}

/// #543: typed `Assign*` counterparts to the typed `Lookup*` readers, plus the
/// `LookupFloat`/`AssignFloat` pair. Before this, a Rhai binding could *read* a
/// number/bool/float out of State (`LookupNumber`/`LookupBool`/`LookupFloat`)
/// but could only ever *assign* a string — so a value written from a script was
/// invisible to the typed readers. Round-trip each typed pair through a real
/// script, and confirm the native-side variant really landed (not a string, and
/// — the #542 case — a float that keeps its fraction rather than truncating).
#[test]
fn typed_assign_roundtrip() {
  use latexml_core::state;
  fresh_state();
  load_script(
    r##"
      AssignValue("ta:n", 7);
      AssignFloat("ta:f", 10.95);
      AssignValue("ta:b", true);
      AssignValue("ta:s", "hi");
      // 3-arg scoped forms: global so they survive the script's own group.
      AssignValue("ta:ng", 42, "global");
      AssignFloat("ta:fg", 3.5, "global");

      // Round-trip each value back THROUGH the bindings (not just the Rust
      // side). Range/equality witnesses dodge float-formatting fragility.
      AssignValue("ta:n_ok", if LookupNumber("ta:n") == 7 { "ok" } else { "bad" }, "global");
      AssignValue("ta:f_ok", if LookupFloat("ta:f") > 10.9 && LookupFloat("ta:f") < 11.0 { "ok" } else { "bad" }, "global");
      AssignValue("ta:b_ok", if LookupBool("ta:b") { "ok" } else { "bad" }, "global");
      AssignValue("ta:s_ok", if LookupString("ta:s") == "hi" { "ok" } else { "bad" }, "global");
    "##,
  )
  .expect("typed-assign surface script should load cleanly");
  // Through-the-binding round-trips.
  assert_eq!(
    lookup_str("ta:n_ok"),
    "ok",
    "AssignValue(int) -> LookupNumber"
  );
  assert_eq!(
    lookup_str("ta:f_ok"),
    "ok",
    "AssignFloat -> LookupFloat keeps the fraction"
  );
  assert_eq!(
    lookup_str("ta:b_ok"),
    "ok",
    "AssignValue(bool) -> LookupBool"
  );
  assert_eq!(
    lookup_str("ta:s_ok"),
    "ok",
    "AssignValue(string) -> LookupString"
  );
  // Native-side witnesses: the typed variant really landed, and 10.95 kept its
  // fraction (a bare `f64 -> Stored` would floor it to 10 — issue #542).
  assert_eq!(
    state::lookup_number("ta:n").map(|n| n.0),
    Some(7),
    "ta:n reads as Number(7)"
  );
  let f = state::lookup_float("ta:f").expect("ta:f is a Float");
  assert!(
    (f.0 - 10.95).abs() < 1e-9,
    "AssignFloat stored 10.95, got {}",
    f.0
  );
  assert!(state::lookup_bool("ta:b"), "ta:b is Bool(true)");
  // 3-arg global forms survive the script's top-level group.
  assert_eq!(state::lookup_number("ta:ng").map(|n| n.0), Some(42));
  assert!((state::lookup_float("ta:fg").expect("ta:fg").0 - 3.5).abs() < 1e-9);
}

/// #796: `Let(a, b, scope)` — Perl's `Let` takes a scope (Package.pm:383). Inside a group, a
/// "global" `\let` survives the group's end; a "local" one and the 2-arg default do not.
#[test]
fn let_takes_a_scope() {
  use latexml_core::{T_CS, state};
  fresh_state();
  load_script(r##"RawTeX("\\def\\lsfoo{FOO}");"##).expect("define \\lsfoo");
  state::push_frame();
  load_script(
    r##"
      Let("\\lsglobal", "\\lsfoo", "global");
      Let("\\lslocal", "\\lsfoo", "local");
      Let("\\lsdefault", "\\lsfoo");
      AssignValue("ls:inside", if IsDefined("\\lslocal") && IsDefined("\\lsdefault") { "both" } else { "missing" }, "global");
    "##,
  )
  .expect("scoped Let script should load cleanly");
  state::pop_frame().expect("pop the test's group");
  assert_eq!(
    lookup_str("ls:inside"),
    "both",
    "local and default Let hold inside the group"
  );
  assert!(
    state::x_equals(&T_CS!("\\lsglobal"), &T_CS!("\\lsfoo")),
    "a global Let survives the group"
  );
  assert!(
    state::lookup_meaning(&T_CS!("\\lslocal")).is_none(),
    "a local Let ends with the group"
  );
  assert!(
    state::lookup_meaning(&T_CS!("\\lsdefault")).is_none(),
    "the 2-arg Let is local"
  );
}

/// #796: `Let` and its token-taking siblings take a string as a control-sequence name, or any `Token` as is (Perl
/// `Package.pm:383-390`), so Perl's `Let(T_ACTIVE(" "), '\space')`, `Let(T_MATH, …)`, `Let(T_ALIGN, '\&')` port.
#[test]
fn let_takes_any_token() {
  use latexml_core::{T_ACTIVE, T_CS, T_MATH, T_OTHER, common::store::Stored, state};
  fresh_state();
  load_script(r##"RawTeX("\\def\\ltfoo{FOO}");"##).expect("define \\ltfoo");
  let math_before = state::lookup_definition_stored(&T_MATH!()).expect("lookup $");
  let tilde_before = state::lookup_meaning(&T_ACTIVE!('~'));
  state::push_frame();
  load_script(
    r##"
      Let(T_ACTIVE("~"), "\\ltfoo");
      AssignValue("lt:tilde", UnTeX(Expand(T_ACTIVE("~"))), "global");
      Let(T_MATH(), "\\ltfoo");
      Let("\\ltx", T_OTHER("a"));
      AssignValue("lt:xeq", if XEquals("\\ltx", T_OTHER("a")) && IsDefined("\\ltx") { "eq" } else { "ne" }, "global");
      Let(Token("+", CC_ACTIVE()), T_OTHER("b"));
      AssignValue("lt:plus", if XEquals(T_ACTIVE("+"), Token("b", CC_OTHER())) { "eq" } else { "ne" }, "global");
      Let(T_ACTIVE("?"), "\\ltfoo", "global");
      Let(T_ACTIVE("="), T_ACTIVE("~"));
      AssignValue("lt:assign", UnTeX(Expand(Tokens([T_ACTIVE("="), T_OTHER("x"), T_CS("\\ltfoo")]))), "global");
      AssignValue("lt:tokens1", UnTeX(Expand(Tokens(T_CS("\\ltfoo")))), "global");
      AssignValue("lt:meaning", ToString(LookupMeaning(T_OTHER("a"))), "global");
      AssignValue("lt:def", if LookupDefinition(T_ACTIVE("~")) == () { "none" } else { "some" }, "global");
      AssignValue("lt:digest", ToString(Digest(T_CS("\\ltfoo"))), "global");
    "##,
  )
  .expect("token-taking Let script should load cleanly");
  assert_eq!(
    lookup_str("lt:tilde"),
    "FOO",
    "~ let to \\ltfoo expands as \\ltfoo"
  );
  assert!(
    state::lookup_definition_stored(&T_MATH!()).expect("lookup $")
      == state::lookup_meaning(&T_CS!("\\ltfoo")),
    "Let(T_MATH(), …) gives $ the meaning of \\ltfoo"
  );
  assert!(
    matches!(state::lookup_meaning(&T_CS!("\\ltx")), Some(Stored::Token(t)) if t == T_OTHER!("a")),
    "\\ltx is the character a"
  );
  assert_eq!(lookup_str("lt:xeq"), "eq");
  assert!(
    matches!(state::lookup_meaning(&T_ACTIVE!('+')), Some(Stored::Token(t)) if t == T_OTHER!("b")),
    "a Token on both sides: the active + is the character b"
  );
  assert_eq!(lookup_str("lt:plus"), "eq");
  assert_eq!(
    lookup_str("lt:assign"),
    "FOOxFOO",
    "Let takes tokens; Tokens([...]) builds a list"
  );
  // revW3c: Perl's `Tokens(@tokens)` with one Token (was "Function not found").
  assert_eq!(lookup_str("lt:tokens1"), "FOO");
  assert_eq!(
    lookup_str("lt:meaning"),
    "a",
    "a character's meaning is itself"
  );
  assert_eq!(lookup_str("lt:def"), "some");
  assert_eq!(lookup_str("lt:digest"), "FOO", "Digest takes a Token");
  state::pop_frame().expect("pop the test's group");
  assert!(
    state::lookup_definition_stored(&T_MATH!()).expect("lookup $") == math_before,
    "a local Let of $ ends with the group"
  );
  assert!(
    state::lookup_meaning(&T_ACTIVE!('~')) == tilde_before,
    "a local Let of ~ ends with the group"
  );
  assert!(
    state::x_equals(&T_ACTIVE!('?'), &T_CS!("\\ltfoo")),
    "a global Let of a Token survives the group"
  );
  // A token list where a token is meant is an error naming the call, as `Tokens` is not a `Token`.
  for (src, call) in [
    (
      r##"Let(T_ACTIVE("~"), TokenizeInternal("\\a\\b"));"##,
      "Let",
    ),
    (
      r##"Let(TokenizeInternal("\\relax"), "\\ltfoo", "global");"##,
      "Let",
    ),
    (
      r##"XEquals(TokenizeInternal("\\relax"), "\\relax");"##,
      "XEquals",
    ),
  ] {
    let err = load_script(src)
      .expect_err("a Tokens is not a Token")
      .to_string();
    assert!(err.contains(call) && err.contains("Token"), "{src}: {err}");
  }
  // As `Let!` (`state::let_definition`): a provide-only binding load declines a `Let` of a name defined before it.
  load_script(r##"RawTeX("\\def\\ltkept{KEPT}");"##).expect("define \\ltkept");
  {
    use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard, ProvideOnlyGuard};
    let _origin = OriginGuard::new(DefinitionOrigin::Binding);
    let _provide = ProvideOnlyGuard::new();
    load_script(r##"Let("\\ltkept", "\\ltfoo"); Let(T_ACTIVE("<"), "\\ltfoo");"##)
      .expect("provide-only Let script should load cleanly");
  }
  assert!(
    !state::x_equals(&T_CS!("\\ltkept"), &T_CS!("\\ltfoo")),
    "a provide-only load keeps the earlier \\ltkept"
  );
  assert!(
    state::x_equals(&T_ACTIVE!('<'), &T_CS!("\\ltfoo")),
    "a provide-only load still lets an undefined token"
  );
}

/// #540: the value-table list family (`PushValue`/`PopValue`/`UnshiftValue`/
/// `ShiftValue`, Perl `Package.pm` L265-279) plus the dedicated search-path
/// bindings. As of #561 `SEARCHPATHS` is itself a group-scoped value-table list
/// (like `GRAPHICSPATHS`, and like Perl's default-local `AssignValue`), so both
/// the dedicated `PrependSearchPath`/`AppendSearchPath` bindings and a plain
/// `PushValue("SEARCHPATHS", dir)` reach the list `find_file` resolves against.
#[test]
fn pushvalue_family_and_search_paths() {
  use latexml_core::state;
  fresh_state();
  load_script(
    r##"
      // Value-table list family: push/pop/unshift/shift a global queue.
      PushValue("l540", "a");
      PushValue("l540", "b");
      PushValue("l540", "c");            // ["a","b","c"]
      let p = PopValue("l540");          // "c"  -> ["a","b"]
      AssignValue("l540:pop_ok", if p == "c" { "ok" } else { "bad" }, "global");
      UnshiftValue("l540", "z");         // ["z","a","b"]
      let s = ShiftValue("l540");        // "z"  -> ["a","b"]
      AssignValue("l540:shift_ok", if s == "z" { "ok" } else { "bad" }, "global");

      // Dedicated search-path bindings. As of #561 SEARCHPATHS is a group-scoped
      // value-table list (like GRAPHICSPATHS), so these write that list globally.
      PrependSearchPath("/540/prepended");
      AppendSearchPath("/540/appended");

      // GRAPHICSPATHS is value-table-backed, so PushValue reaches it (the
      // recommended pattern where the target really is a value-table list).
      PushValue("GRAPHICSPATHS", "/540/gfx");
    "##,
  )
  .expect("pushvalue-family script should load cleanly");
  // Through-the-binding return values.
  assert_eq!(
    lookup_str("l540:pop_ok"),
    "ok",
    "PopValue returns the last pushed"
  );
  assert_eq!(
    lookup_str("l540:shift_ok"),
    "ok",
    "ShiftValue returns the unshifted front"
  );
  // Native-side witness: the queue is [a,b] after push*3 + pop + unshift + shift.
  let items = state::lookup_value("l540")
    .and_then(|v| v.list_items())
    .expect("l540 is a list value");
  assert_eq!(
    items,
    vec!["a".to_string(), "b".to_string()],
    "final queue = [a,b]"
  );
  // Native-side witness: the group-scoped SEARCHPATHS value-table list moved.
  let paths = state::get_search_paths();
  assert_eq!(
    paths.first().map(String::as_str),
    Some("/540/prepended"),
    "PrependSearchPath puts the dir first, got {paths:?}"
  );
  assert!(
    paths.iter().any(|p| p == "/540/appended"),
    "AppendSearchPath adds the dir, got {paths:?}"
  );
  // #561: SEARCHPATHS is now value-table-backed too (group-scoped, like
  // GRAPHICSPATHS and like Perl's default-local `AssignValue`), so the dedicated
  // Prepend/AppendSearchPath bindings — and a `PushValue("SEARCHPATHS", …)` —
  // reach file resolution through the same list.
  assert!(
    state::lookup_value("SEARCHPATHS").is_some(),
    "SEARCHPATHS is a group-scoped value-table list as of #561"
  );
  // GRAPHICSPATHS is likewise value-table-backed, so PushValue reaches it.
  assert!(
    state::get_graphics_paths().iter().any(|p| p == "/540/gfx"),
    "PushValue reaches the value-table-backed GRAPHICSPATHS, got {:?}",
    state::get_graphics_paths()
  );
}

/// #540 (generalized): the list ops carry any Rhai-representable value, not just
/// strings. An int/float/bool round-trips as its own type (not stringified), and
/// a `Tokens` value survives a push/pop cycle. Perl's `PushValue` is untyped and
/// the State layer holds any `Stored`; only the binding used to narrow to strings.
#[test]
fn pushvalue_preserves_types() {
  fresh_state();
  load_script(
    r##"
      PushValue("tv", 7);                            // int
      PushValue("tv", 2.5);                          // float
      PushValue("tv", true);                         // bool
      PushValue("tv", TokenizeInternal("\\alpha"));  // Tokens
      // Pop back LIFO: Tokens, bool, float, int.
      let t = PopValue("tv");
      let b = PopValue("tv");
      let f = PopValue("tv");
      let i = PopValue("tv");
      AssignValue("tv:tok", if UnTeX(t).contains("alpha") { "ok" } else { "bad" }, "global");
      AssignValue("tv:bool", if b { "ok" } else { "bad" }, "global");
      AssignValue("tv:float", if f == 2.5 { "ok" } else { "bad" }, "global");
      AssignValue("tv:int", if i == 7 { "ok" } else { "bad" }, "global");
      // The point of the generalization: a popped int is an i64, NOT a string.
      AssignValue("tv:int_type", type_of(i), "global");

      // A digested handle survives the round-trip too (separate key, to keep the
      // LIFO ordering above intact).
      PushValue("tvd", DigestText("qq"));
      let d = PopValue("tvd");
      AssignValue("tvd:ok", if ToString(d) == "qq" { "ok" } else { "bad" }, "global");
    "##,
  )
  .expect("typed-push script should load cleanly");
  assert_eq!(
    lookup_str("tv:tok"),
    "ok",
    "Tokens survive a push/pop cycle"
  );
  assert_eq!(lookup_str("tv:bool"), "ok", "bool round-trips as bool");
  assert_eq!(lookup_str("tv:float"), "ok", "float round-trips as float");
  assert_eq!(lookup_str("tv:int"), "ok", "int round-trips as int");
  assert_eq!(
    lookup_str("tv:int_type"),
    "i64",
    "a popped int is a typed i64, not a stringified value"
  );
  assert_eq!(lookup_str("tvd:ok"), "ok", "a digested handle round-trips");
}

/// #539: LaTeX document hooks exposed to Rhai. `AtBeginDocument`/`AtEndDocument`
/// push a Tokens body onto the `@at@begin@document`/`@at@end@document` value-table
/// lists (Perl `Package.pm` L2815/L2830; native macro `latex_constructs.rs:3368`),
/// which the engine digests at `\begin{document}`/`\end{document}`. Both a
/// TeX-source string and a `Tokens` value are accepted.
#[test]
fn document_hooks_at_begin_end() {
  use latexml_core::state;
  fresh_state();
  load_script(
    r##"
      AtBeginDocument("\\def\\hookbegin{B}");
      AtBeginDocument(TokenizeInternal("\\relax"));  // Tokens overload
      AtEndDocument("\\def\\hookend{E}");
    "##,
  )
  .expect("document-hooks script should load cleanly");
  // The hooks landed on the value-table keys the engine consumes at \begin/\end.
  let begin = state::lookup_tokens("@at@begin@document")
    .expect("@at@begin@document hook list exists")
    .to_string();
  assert!(
    begin.contains("hookbegin"),
    "AtBeginDocument pushed the string body, got: {begin}"
  );
  assert!(
    begin.contains("relax"),
    "AtBeginDocument Tokens overload pushed too, got: {begin}"
  );
  let end = state::lookup_tokens("@at@end@document")
    .expect("@at@end@document hook list exists")
    .to_string();
  assert!(
    end.contains("hookend"),
    "AtEndDocument pushed the body, got: {end}"
  );
}

/// Wave-B definition forms: DefRegister (count + dimen), DefConditional
/// (Rhai test driven from real TeX), DefKeyVal, DefLigature, DefMath.
#[test]
fn pool_surface_definition_forms() {
  fresh_state();
  load_script(
    r##"
      DefRegister("\\wbcount", 42);
      DefRegister("\\wbdimen", "5pt");
      DefKeyVal("WB", "color", "");
      DefLigature("ff", "F");
      DefMath("\\wbsum", "∑", #{ role: "SUMOP", meaning: "sum" });
      DefConditional("\\ifwb{}", |x| UnTeX(x) == "on"); // the test is given Tokens, as Perl's
      DefMacro("\\wbprobe{}", |gullet, x| "\\ifwb{" + x + "}YES\\else NO\\fi");
    "##,
  )
  .expect("wave-B surface script should load cleanly");
  // Registers installed and readable through the native register store.
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\wbcount"))
      .expect("lookup")
      .is_some(),
    "\\wbcount register installed"
  );
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\wbdimen"))
      .expect("lookup")
      .is_some(),
    "\\wbdimen register installed"
  );
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\wbsum"))
      .expect("lookup")
      .is_some(),
    "DefMath \\wbsum installed"
  );
  // The conditional drives real expansion: \ifwb{on} -> YES, \ifwb{off} -> NO.
  let on = gullet::do_expand(mouth::tokenize_internal("\\wbprobe{on}")).expect("expand on");
  assert_eq!(on.to_string().trim(), "YES", "conditional true branch");
  let off = gullet::do_expand(mouth::tokenize_internal("\\wbprobe{off}")).expect("expand off");
  assert_eq!(off.to_string().trim(), "NO", "conditional false branch");
}

fn lookup_str(key: &str) -> String {
  match latexml_core::state::lookup_value(key) {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  }
}

/// #634: the constructor-argument boundary. A Rhai imperative body must receive
/// an `Undigested` arg as `Tokens` (Perl `Constructor.pm:137` hands `getArgs`,
/// which keeps an undigested reader's arg as raw Tokens), a normal digested arg
/// as an opaque `Digested` handle, and an omitted optional as unit. This guards
/// `ctor_arg_to_dynamic` directly — the one body-invocation path that passes a
/// live typed value rather than a stringified form — without needing a Document.
#[test]
fn ctor_arg_boundary_maps_undigested_to_tokens() {
  use latexml_core::{
    binding::content::digest_text, digested::Digested, reset_thread_engine, tokens::Tokens,
  };
  fresh_state();

  // An `Undigested` arg is a `Digested::Postponed(Tokens)` in Rust.
  let undigested: Digested = Digested::from(mouth::tokenize_internal("hi"));
  let dyn_und = ctor_arg_to_dynamic(&Some(undigested));
  assert!(
    dyn_und.is::<Tokens>(),
    "an Undigested arg must reach the body as Tokens, got {}",
    dyn_und.type_name()
  );

  // A normal `{}` arg digests to a box/list — stays an opaque Digested handle.
  let digested = digest_text(mouth::tokenize_internal("ab")).expect("digest");
  assert!(
    digested.raw_tokens().is_none(),
    "a digested {{}} arg must not be a Postponed(Tokens)"
  );
  let dyn_dig = ctor_arg_to_dynamic(&Some(digested));
  assert!(
    dyn_dig.is::<Digested>(),
    "a normal digested arg must stay a Digested handle, got {}",
    dyn_dig.type_name()
  );

  // An omitted optional is Rhai unit.
  assert!(
    ctor_arg_to_dynamic(&None).is_unit(),
    "an omitted optional arg must be unit"
  );

  reset_thread_engine();
}

/// Conformance: the *same* `afterDigest` constructor defined two ways —
/// macro-style (calling `ConstructorBuilder` directly, as `DefConstructor!`
/// lowers) and via Rhai (which now also routes through `ConstructorBuilder`) —
/// produces identical behaviour. This is the anti-drift guard between
/// `setup_binding_language.rs` and the Rhai layer.
#[test]
fn builder_conformance_macro_style_vs_rhai_afterdigest() {
  use latexml_core::binding::def::builder::{ConstructorBuilder, OptionValue};

  fresh_state();

  // (1) Macro-style: build \mfoo via ConstructorBuilder; afterDigest is a
  // native Rust closure reading the whatsit's first arg.
  let after: DigestionClosure = Rc::new(|w: &mut Whatsit| -> Result<Vec<Digested>> {
    let s = match w.get_arg(1) {
      Some(d) => d.untex()?,
      None => String::new(),
    };
    latexml_core::state::assign_value("conf:m", s, Some(Scope::Global));
    Ok(Vec::new())
  });
  ConstructorBuilder::new("\\mfoo{}")
    .expect("builder")
    .replacement(template_replacement("<ltx:text>#1</ltx:text>").expect("template"))
    .set_option("mode", OptionValue::Str("text".to_string()))
    .expect("set_option")
    .after_digest(after)
    .install()
    .expect("install");
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\mfoo{ZED}")).expect("digest mfoo");

  // (2) Rhai: the equivalent \rfoo — same builder under the hood; afterDigest
  // receives the whatsit (#716).
  load_script(
    r#"DefConstructor("\\rfoo{}", "<ltx:text>#1</ltx:text>", #{
           mode: "text",
           afterDigest: |stomach, whatsit| { AssignValue("conf:r", ToString(whatsit.getArg(1)), "global"); }
         });"#,
  )
  .expect("load");
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\rfoo{ZED}")).expect("digest rfoo");

  let m = lookup_str("conf:m");
  let r = lookup_str("conf:r");
  assert_eq!(m, "ZED", "macro-style afterDigest did not capture the arg");
  assert_eq!(
    m, r,
    "macro-style and Rhai afterDigest diverged: {m:?} vs {r:?}"
  );
  latexml_core::reset_thread_engine();
}

#[test]
fn m1_script_macro_expands_through_real_gullet() {
  fresh_state();
  let n = load_script(
    r#"
        DefMacro("\\twice{}", |gullet, x| Tokens(x, x));
        DefMacro("\\greet{}", |gullet, name| "Hello, " + name + "!");
      "#,
  )
  .expect("load_script");
  assert_eq!(n, 2);

  let out = gullet::do_expand(mouth::tokenize_internal(r"\twice{ab}")).expect("expand twice");
  assert_eq!(out.to_string(), "abab");

  let out = gullet::do_expand(mouth::tokenize_internal(r"\greet{World}")).expect("expand greet");
  assert_eq!(out.to_string(), "Hello, World!");

  latexml_core::reset_thread_engine();
}

/// A string body is packed unchecked, as Perl's `Expandable->new` takes it (Expandable.pm:29-31), and a
/// single Token is wrapped unchecked (:31-32): the unbalanced-brace Fatal (:33-35) is for a Tokens body
/// only. So `\lb` / `\rb` define and expand to their braces through `DefMacro` (plain and option bag),
/// `DefMacroI` (a string or a Token) and `DeclareOption` (a string, which Perl hands to `DefMacroI`,
/// Package.pm:2427-2428); parameters are still packed.
#[test]
fn string_body_macro_is_packed_without_a_balance_check() {
  fresh_state();
  let n = load_script(
    r#"
        DefMacro("\\lb", "{");
        DefMacro("\\rb", "}", #{ long: true });
        DefMacro("\\pair{}", "(#1)", #{ long: true });
        DefMacroI("\\lbi", (), "{");
        DefMacroI("\\rbt", (), Token("}", CC_END()));
        DeclareOption("lbopt", "{");
      "#,
  )
  .expect("an unbalanced string body defines, as in Perl");
  assert_eq!(n, 6);
  let out = gullet::do_expand(mouth::tokenize_internal(
    r"\lb x\rb\pair{ab}\lbi y\rbt\ds@lbopt z\rb",
  ))
  .expect("expand");
  assert_eq!(out.to_string(), "{x}(ab){y}{z}");
  let braces: Vec<_> = out
    .unlist_ref()
    .iter()
    .filter(|t| matches!(t.to_string().as_str(), "{" | "}"))
    .map(|t| t.get_catcode())
    .collect();
  use latexml_core::token::Catcode;
  assert!(
    braces
      .iter()
      .zip([Catcode::BEGIN, Catcode::END].iter().cycle())
      .all(|(got, want)| got == want),
    "the braces keep their group catcodes: {braces:?}"
  );
  assert_eq!(braces.len(), 6);
  latexml_core::reset_thread_engine();
}

#[test]
fn m1_expansion_to_control_sequence_is_faithful() {
  fresh_state();
  load_script(r#"DefMacro("\\emphx{}", |gullet, x| "\\textit{" + x + "}");"#).expect("load");
  let out = gullet::do_expand(mouth::tokenize_internal(r"\emphx{hi}")).expect("expand");
  assert_eq!(out.to_string(), r"\textit{hi}");
  latexml_core::reset_thread_engine();
}

#[test]
fn cache_reuses_compiled_script_and_still_wires() {
  fresh_state();
  let src = r#"DefMacro("\\dup{}", |gullet, x| Tokens(x, x));"#;
  assert_eq!(load_script(src).expect("first load"), 1);
  // Second load is a cache hit (no recompile) but still installs the binding.
  assert_eq!(load_script(src).expect("second load"), 1);
  let out = gullet::do_expand(mouth::tokenize_internal(r"\dup{yo}")).expect("expand");
  assert_eq!(out.to_string(), "yoyo");
  latexml_core::reset_thread_engine();
}

#[test]
fn load_file_reads_and_installs() {
  fresh_state();
  let path = std::env::temp_dir().join("lx_script_bindings_load_file_test.sty.rhai");
  std::fs::write(
    &path,
    r#"DefMacro("\\trip{}", |gullet, x| Tokens(x, x, x));"#,
  )
  .expect("write temp");
  let n = load_file(path.to_str().unwrap()).expect("load_file");
  assert_eq!(n, 1);
  let out = gullet::do_expand(mouth::tokenize_internal(r"\trip{ab}")).expect("expand");
  assert_eq!(out.to_string(), "ababab");
  let _ = std::fs::remove_file(&path);
  latexml_core::reset_thread_engine();
}

/// Translation of the Perl doc example:
///   DeclareOption('opt', sub { Digest(Tokenize('\relax')); });
/// We add a marker assignment so the test can observe the body ran.
#[test]
fn declare_option_registers_and_runs() {
  fresh_state();
  load_script(
    r#"DeclareOption("opt", || {
           Digest(Tokenize("\\relax"));
           AssignValue("script:opt_ran", "yes", "global");
         });"#,
  )
  .expect("load");
  // Invoke the option by digesting its generated \ds@opt primitive.
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\ds@opt")).expect("digest \\ds@opt");
  let ran = match latexml_core::state::lookup_value("script:opt_ran") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(
    ran, "yes",
    "DeclareOption body (Tokenize+Digest) did not run"
  );
  latexml_core::reset_thread_engine();
}

/// Issue #944: an option name is never a prototype (Perl Package.pm:2423-2428 names `\ds@<option>` whole), so a
/// closure handler named `a-b` defines the single control sequence `\ds@a-b`, not `\ds@a` with a parameter `-b`.
#[test]
fn declare_option_closure_name_is_one_control_sequence() {
  fresh_state();
  load_script(
    r#"DeclareOption("some-option2.0+", || { AssignValue("script:dash_ran", "yes", "global"); });"#,
  )
  .expect("load");
  let cs = latexml_core::T_CS!("\\ds@some-option2.0+");
  assert!(
    latexml_core::state::lookup_definition(&cs)
      .expect("lookup")
      .is_some(),
    "\\ds@some-option2.0+ not defined as one control sequence"
  );
  latexml_core::stomach::digest(Tokens::new(vec![cs])).expect("digest the handler");
  let ran = match latexml_core::state::lookup_value("script:dash_ran") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(ran, "yes", "the dashed option's closure did not run");
  latexml_core::reset_thread_engine();
}

/// Issue #944, the compiled side: the `DeclareOption!` macro names `\ds@<option>` whole in both its closure and its
/// string-body arms, so a punctuated name is one control sequence there too.
#[test]
fn declare_option_macro_names_are_one_control_sequence() {
  fn declare() -> Result<()> {
    use latexml_package::prelude::*;
    DeclareOption!("rust-closure2.0+", {
      AssignValue!("rust:dash_ran" => "yes", Some(Scope::Global));
    });
    DeclareOption!("rust-string2.0+", "\\gdef\\rustdash{yes}");
    Ok(())
  }
  fresh_state();
  declare().expect("declare");
  for name in ["\\ds@rust-closure2.0+", "\\ds@rust-string2.0+"] {
    let cs = latexml_core::T_CS!(name);
    assert!(
      latexml_core::state::lookup_definition(&cs)
        .expect("lookup")
        .is_some(),
      "{name} not defined as one control sequence"
    );
    latexml_core::stomach::digest(Tokens::new(vec![cs])).expect("digest the handler");
  }
  let ran = match latexml_core::state::lookup_value("rust:dash_ran") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(ran, "yes", "the dashed option's closure did not run");
  let out = gullet::do_expand(mouth::tokenize_internal(r"\rustdash")).expect("expand");
  assert_eq!(
    out.to_string(),
    "yes",
    "the dashed option's string body did not run"
  );
  latexml_core::reset_thread_engine();
}

/// The option names `@declaredoptions` holds, in order.
fn declared_options() -> Vec<String> {
  latexml_core::state::lookup_vecdeque("@declaredoptions")
    .unwrap_or_default()
    .into_iter()
    .map(|s| match s {
      Stored::String(s) => arena::to_string(s),
      other => panic!("@declaredoptions holds a non-string {other:?}"),
    })
    .collect()
}

/// Perl `DeclareOption($option, undef)` (Package.pm:2424-2425) defines `\ds@<option>` as a primitive with no code: the
/// Rhai `DeclareOption("opt", ())` declares the option, and running it does nothing, quietly.
#[test]
fn declare_option_undef_body_is_a_noop() {
  fresh_state();
  load_script(r#"DeclareOption("quiet-opt", ());"#).expect("load");
  assert_eq!(declared_options(), ["quiet-opt"]);
  let cs = latexml_core::T_CS!("\\ds@quiet-opt");
  assert!(
    matches!(
      latexml_core::state::lookup_meaning(&cs),
      Some(Stored::Primitive(_))
    ),
    "\\ds@quiet-opt is not a primitive"
  );
  let boxes = latexml_core::stomach::digest(Tokens::new(vec![cs])).expect("digest the handler");
  assert_eq!(boxes.to_string(), "", "the no-op handler produced output");
  latexml_core::reset_thread_engine();
}

/// Perl `DeclareOption` (Package.pm:2421-2423) reads an empty name as false, as undef: the default handler
/// `\default@ds`, not `\ds@`, and not a declared option. The Rhai closure and string-body forms both.
#[test]
fn declare_option_empty_name_is_the_default_handler() {
  fresh_state();
  load_script(r#"DeclareOption("", || { AssignValue("script:default_ran", "yes", "global"); });"#)
    .expect("load");
  let default = latexml_core::T_CS!("\\default@ds");
  latexml_core::stomach::digest(Tokens::new(vec![default])).expect("digest the default handler");
  let ran = match latexml_core::state::lookup_value("script:default_ran") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(ran, "yes", "the empty-named closure is not \\default@ds");
  load_script(r#"DeclareOption("", "\\gdef\\defaultstr{yes}");"#).expect("load");
  latexml_core::stomach::digest(Tokens::new(vec![default])).expect("digest the default handler");
  let out = gullet::do_expand(mouth::tokenize_internal(r"\defaultstr")).expect("expand");
  assert_eq!(
    out.to_string(),
    "yes",
    "the empty-named string body is not \\default@ds"
  );
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\ds@"))
      .expect("lookup")
      .is_none(),
    "an empty name defined \\ds@"
  );
  assert!(
    declared_options().is_empty(),
    "the default handler was declared as an option"
  );
  latexml_core::reset_thread_engine();
}

/// The compiled `DeclareOption!` macro reads an empty name as Perl does (Package.pm:2421-2423): `\default@ds`, in its
/// closure and string-body arms.
#[test]
fn declare_option_macro_empty_name_is_the_default_handler() {
  fn declare_closure() -> Result<()> {
    use latexml_package::prelude::*;
    DeclareOption!("", {
      AssignValue!("rust:default_ran" => "yes", Some(Scope::Global));
    });
    Ok(())
  }
  fn declare_string() -> Result<()> {
    use latexml_package::prelude::*;
    DeclareOption!("", "\\gdef\\rustdefault{yes}");
    Ok(())
  }
  fresh_state();
  let default = latexml_core::T_CS!("\\default@ds");
  declare_closure().expect("declare");
  latexml_core::stomach::digest(Tokens::new(vec![default])).expect("digest the default handler");
  let ran = match latexml_core::state::lookup_value("rust:default_ran") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(ran, "yes", "the empty-named closure is not \\default@ds");
  declare_string().expect("declare");
  latexml_core::stomach::digest(Tokens::new(vec![default])).expect("digest the default handler");
  let out = gullet::do_expand(mouth::tokenize_internal(r"\rustdefault")).expect("expand");
  assert_eq!(
    out.to_string(),
    "yes",
    "the empty-named string body is not \\default@ds"
  );
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\ds@"))
      .expect("lookup")
      .is_none(),
    "an empty name defined \\ds@"
  );
  assert!(
    declared_options().is_empty(),
    "the default handler was declared as an option"
  );
  latexml_core::reset_thread_engine();
}

/// The `DefConstructor` option-bag form: a trailing Rhai map `#{ … }` with
/// named options (any order, omittable) including a closure-valued
/// `afterDigest` — the analog of the macro's `key => value` options.
#[test]
fn constructor_options_map_runs_afterdigest() {
  fresh_state();
  // The afterDigest body receives the in-flight whatsit (Perl's `$whatsit`, #716).
  load_script(
    r#"DefConstructor("\\opt{}", "<ltx:text>#1</ltx:text>", #{
           mode: "text",
           afterDigest: |stomach, whatsit| { AssignValue("script:cad", ToString(whatsit.getArg(1)), "global"); }
         });"#,
  )
  .expect("load");
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\opt{HELLO}")).expect("digest \\opt");
  let ran = match latexml_core::state::lookup_value("script:cad") {
    Some(Stored::String(s)) => arena::to_string(s),
    _ => String::new(),
  };
  assert_eq!(
    ran, "HELLO",
    "afterDigest body did not read the whatsit arg via its whatsit argument"
  );
  latexml_core::reset_thread_engine();
}

/// Option-bag parity: `DefPrimitive(proto, body, #{ beforeDigest, afterDigest })`
/// must accept the digest-hook CLOSURES, exactly as the compile-time
/// `DefPrimitive!` macro does (`defi_opts!`'s generic `before_digest`/`after_digest`
/// arms). Previously the Rhai primitive option map was scalar-only, silently
/// dropping the hook keys. Order: beforeDigest → body → afterDigest.
#[test]
fn primitive_option_bag_runs_before_and_after_digest() {
  fresh_state();
  load_script(
    r#"
      DefPrimitive("\\optbagprim", || { AssignValue("optbag:primlog", LookupString("optbag:primlog") + "X", "global"); }, #{
        beforeDigest: || { AssignValue("optbag:primlog", LookupString("optbag:primlog") + "B", "global"); },
        afterDigest:  || { AssignValue("optbag:primlog", LookupString("optbag:primlog") + "A", "global"); }
      });
    "#,
  )
  .expect("DefPrimitive with a beforeDigest/afterDigest option bag must load");
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\optbagprim"))
    .expect("digest \\optbagprim");
  assert_eq!(
    lookup_str("optbag:primlog"),
    "BXA",
    "beforeDigest, primitive body, afterDigest must run in order"
  );
  latexml_core::reset_thread_engine();
}

/// Option-bag parity: `DefMath(proto, pres, #{ beforeDigest, afterDigest })` — a
/// `MathPrimitive` runs only the digest pair, and both must fire from the option
/// bag (previously scalar-only). Driven in math mode via `$\optbagmath$`.
#[test]
fn math_option_bag_runs_digest_hooks() {
  fresh_state();
  load_script(
    r#"
      DefMath("\\optbagmath", "∑", #{
        role: "SUMOP",
        beforeDigest: || { AssignValue("optbag:mathlog", LookupString("optbag:mathlog") + "B", "global"); },
        afterDigest:  || { AssignValue("optbag:mathlog", LookupString("optbag:mathlog") + "A", "global"); }
      });
    "#,
  )
  .expect("DefMath with a beforeDigest/afterDigest option bag must load");
  latexml_core::stomach::digest(mouth::tokenize_internal(r"$\optbagmath$"))
    .expect("digest $\\optbagmath$");
  assert_eq!(
    lookup_str("optbag:mathlog"),
    "BA",
    "DefMath beforeDigest then afterDigest must both run"
  );
  latexml_core::reset_thread_engine();
}

/// Regression for #314: `LookupTokens("class_options")` panicked with
/// "RefCell already borrowed". `class_options` is a `Stored::VecDequeStored`,
/// whose branch in `state::lookup_tokens` reverts each item to Tokens via
/// `mouth::tokenize_internal` — which takes a *mutable* STATE borrow — while
/// the outer immutable `state!()` borrow was still held. The fix drops the
/// borrow before the conversion (mirroring the `Stored::String` branch).
#[test]
fn lookup_tokens_on_vecdeque_value_does_not_panic() {
  fresh_state();
  // Populate class_options exactly as the class-loader does: a queue of
  // option strings (Stored::VecDequeStored of Stored::String).
  latexml_core::state::push_value("class_options", "a4paper").expect("push a4paper");
  latexml_core::state::push_value("class_options", "12pt").expect("push 12pt");
  load_script(r#"AssignValue("ct:opts", UnTeX(LookupTokens("class_options")), "global");"#)
    .expect("LookupTokens on a VecDequeStored value must not panic");
  assert_eq!(
    lookup_str("ct:opts"),
    "a4paper12pt",
    "LookupTokens should revert the queued option strings to their tokens"
  );
  latexml_core::reset_thread_engine();
}

/// #315: `LookupString` is scalar-only. On a list value (`class_options` is a
/// `Stored::VecDequeStored`) it must return "" — never the internal
/// `VecDequeStored[…]` Debug repr it used to leak. Structural access is via
/// `LookupValue` (below), mirroring Perl's `LookupValue` returning the arrayref.
#[test]
fn lookup_string_on_list_value_is_empty_not_leaked() {
  fresh_state();
  latexml_core::state::push_value("class_options", "a4paper").expect("push a4paper");
  latexml_core::state::push_value("class_options", "12pt").expect("push 12pt");
  load_script(r#"AssignValue("ct:s", LookupString("class_options"), "global");"#)
    .expect("LookupString on a list value must not panic or leak");
  let got = lookup_str("ct:s");
  assert!(
    !got.contains("VecDequeStored") && !got.contains("Stored["),
    "LookupString must not leak the internal enum representation, got {got:?}"
  );
  assert_eq!(
    got, "",
    "LookupString is scalar-only; a list value yields \"\""
  );
  latexml_core::reset_thread_engine();
}

/// #315: `LookupValue` exposes a list value AS a Rhai array (mirroring Perl's
/// `LookupValue` returning the arrayref), so the caller reads/iterates/joins it
/// structurally — no invented separator baked into the reversion. Here the
/// script indexes it and joins with its own `|`.
#[test]
fn lookup_value_on_list_returns_rhai_array() {
  fresh_state();
  latexml_core::state::push_value("class_options", "a4paper").expect("push a4paper");
  latexml_core::state::push_value("class_options", "12pt").expect("push 12pt");
  load_script(
    r#"
    let opts = LookupValue("class_options");
    AssignValue("ct:0", opts[0], "global");
    AssignValue("ct:1", opts[1], "global");
    let joined = "";
    for o in opts { if joined != "" { joined += "|"; } joined += o; }
    AssignValue("ct:joined", joined, "global");
    "#,
  )
  .expect("LookupValue on a list value must return an indexable Rhai array");
  assert_eq!(lookup_str("ct:0"), "a4paper", "array element 0");
  assert_eq!(lookup_str("ct:1"), "12pt", "array element 1");
  assert_eq!(
    lookup_str("ct:joined"),
    "a4paper|12pt",
    "the caller joins the array with its own separator — structural, not a baked-in comma"
  );
  latexml_core::reset_thread_engine();
}

/// #319: the diagnostics surface beyond `Warn`/`Error` — `Info`, the
/// `Note`/`Progress` family (side-effecting, must load and run cleanly), and
/// `Fatal` (must abort the script, mirroring Perl `Fatal` which dies).
///
/// #593: also guards the log routing. Matching Perl `Common/Error.pm`, `Note`
/// writes to BOTH the log and stderr, `NoteLog` to the log only, and
/// `NoteSTDERR` to stderr only — previously `NoteLog`/`NoteSTDERR` reached the
/// log from neither (both macros wrote stderr and were level-gated off).
#[test]
fn diagnostics_surface_info_notes_progress_and_fatal() {
  use latexml_core::{
    common::error::{LogStatus, get_status},
    util::logger,
  };
  fresh_state();
  // Capture the log buffer to prove routing (the log write is not stderr-gated).
  logger::bind_log();
  load_script(
    r#"
    Info("test", "obj", "an info message");
    Note("a both note");
    NoteSTDERR("a stderr note");
    NoteLog("a log note");
    ProgressSpinup("stage");
    ProgressStep("working");
    ProgressSpindown("stage");
    "#,
  )
  .expect("non-fatal diagnostics must load and run cleanly");
  let log = logger::flush_log();
  assert!(
    log.contains("a log note"),
    "NoteLog did not reach the log:\n{log}"
  );
  assert!(
    log.contains("a both note"),
    "Note did not reach the log:\n{log}"
  );
  assert!(
    !log.contains("a stderr note"),
    "NoteSTDERR leaked into the log (it must be stderr only):\n{log}"
  );
  // `Debug` means our `Debug!` (DG 2026-11-14): counted at every verbosity, logged only under `--verbose`.
  let debug_script = r#"Debug("a quiet debug"); Debug("cat", "obj", "a quiet record");"#;
  let debugs = get_status(LogStatus::Debug);
  let _ = logger::init(log::LevelFilter::Info);
  logger::bind_log();
  load_script(debug_script).expect("Debug runs");
  let log = logger::flush_log();
  assert_eq!(get_status(LogStatus::Debug), debugs + 2);
  assert!(
    !log.contains("a quiet"),
    "Debug printed without --verbose:\n{log}"
  );
  let _ = logger::init(log::LevelFilter::Debug);
  logger::bind_log();
  load_script(debug_script).expect("Debug runs");
  let log = logger::flush_log();
  let _ = logger::init(log::LevelFilter::Off);
  assert_eq!(get_status(LogStatus::Debug), debugs + 4);
  assert!(log.contains("a quiet debug"), "{log}");
  assert!(log.contains("Debug:cat:obj a quiet record"), "{log}");
  let fatal = load_script(r#"Fatal("internal", "obj", "boom");"#);
  assert!(fatal.is_err(), "Fatal must abort the script, got {fatal:?}");
  // Clear the run tally so the raised fatal doesn't leak into sibling tests.
  latexml_core::common::error::initialize_report();
  latexml_core::reset_thread_engine();
}

/// #317: `RequireResource($resource, %options)` — the option-map form carries
/// `type` (mime), `media`, and `content`. Perl's option name `type` maps to the
/// `Resource`'s `mimetype`. The single-arg form still infers a missing mime from
/// the extension.
#[test]
fn require_resource_option_map_sets_type_media_content() {
  fresh_state();
  latexml_core::state::reset_pending_resources();
  load_script(
    r#"RequireResource("custom.css", #{ type: "text/css", media: "print", content: "body{}" });"#,
  )
  .expect("RequireResource with an option map must load cleanly");
  let pending = latexml_core::state::take_pending_resources();
  assert_eq!(pending.len(), 1, "one resource pushed");
  assert_eq!(pending[0].name, "custom.css");
  assert_eq!(
    pending[0].mimetype, "text/css",
    "Perl `type` maps to mimetype"
  );
  assert_eq!(pending[0].media, "print");
  assert_eq!(pending[0].content, "body{}");

  // The single-arg form still infers the mime from the extension.
  load_script(r#"RequireResource("plain.js");"#).expect("single-arg RequireResource");
  let inferred = latexml_core::state::take_pending_resources();
  assert_eq!(
    inferred[0].mimetype, "text/javascript",
    "js extension infers its mime"
  );
  latexml_core::reset_thread_engine();
}

/// #316: a registration (`DefPrimitive`/`DefMacro`/…) called from INSIDE a
/// definition body — which runs during digestion, not script load — must work,
/// as it does in Perl (a `def*` sub is callable from anywhere). It used to fail
/// "registration called outside a script load" because the deferred body call
/// didn't push its script context onto `CURRENT_SCRIPT`.
#[test]
fn def_primitive_nested_inside_a_primitive_body() {
  fresh_state();
  // `\outer`, when digested, defines `\inner` via a nested DefPrimitive.
  load_script(
    r#"
    DefPrimitive("\\outer", || {
      DefPrimitive("\\inner", || { AssignValue("nested:inner", "ran", "global"); });
    });
    "#,
  )
  .expect("load \\outer");
  // Digesting \outer runs its body → the nested DefPrimitive must NOT error.
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\outer")).expect("digest \\outer");
  assert!(
    latexml_core::state::lookup_definition(&latexml_core::T_CS!("\\inner"))
      .expect("lookup")
      .is_some(),
    "the nested DefPrimitive should have defined \\inner"
  );
  // \inner is now a real primitive whose body runs on digestion.
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\inner")).expect("digest \\inner");
  assert_eq!(lookup_str("nested:inner"), "ran", "\\inner's body ran");
  latexml_core::reset_thread_engine();
}

/// #318: a Rhai `Command` mirroring `std::process::Command` — build with
/// `arg`/`args`/`env`/`current_dir`, `output()` returns `#{status, success,
/// stdout, stderr}`. BookML shells out to `latexmk`/`dvisvgm` during digestion;
/// this is the (trusted-binding) primitive that lets it. Commands are ALLOWED by
/// default (Perl `.ltxml` runs `system()` freely) and BLOCKABLE via
/// `LATEXML_DISABLE_SHELL_ESCAPE` (the opt-out an untrusted deployment sets). Uses
/// POSIX `printf`/`false`, present on the Linux + macOS CI hosts. The env
/// set/unset is kept sequential in one test — no other test reads that var.
#[test]
fn command_output_runs_by_default_and_is_blockable_via_env() {
  fresh_state();
  // Allowed by default (no env set).
  unsafe { std::env::remove_var("LATEXML_DISABLE_SHELL_ESCAPE") };
  // Unix `printf`/`false` don't exist on Windows; use `cmd` there. The
  // shell-escape gate and stdout/status capture under test are platform-agnostic.
  let (ok_cmd, bad_cmd) = if cfg!(windows) {
    (
      r#"let cmd = Command("cmd"); cmd.args(["/C", "echo hello-world"]);"#,
      r#"let bad = Command("cmd"); bad.args(["/C", "exit 1"]);"#,
    )
  } else {
    (
      r#"let cmd = Command("printf"); cmd.args(["%s", "hello-world"]);"#,
      r#"let bad = Command("false");"#,
    )
  };
  load_script(&format!(
    r#"
    {ok_cmd}
    let out = cmd.output();
    AssignValue("cmd:out", out.stdout, "global");
    AssignValue("cmd:ok", if out.success {{ "yes" }} else {{ "no" }}, "global");
    AssignValue("cmd:status", out.status.to_string(), "global");

    {bad_cmd}
    let bout = bad.output();
    AssignValue("cmd:bad", if bout.success {{ "ok" }} else {{ "fail" }}, "global");
    "#
  ))
  .expect("Command(...).output() must run and capture by default");
  // `.trim()` tolerates Windows `echo`'s trailing CRLF; Unix `printf` emits none.
  assert_eq!(
    lookup_str("cmd:out").trim(),
    "hello-world",
    "stdout captured"
  );
  assert_eq!(
    lookup_str("cmd:ok"),
    "yes",
    "the command exits 0 -> success"
  );
  assert_eq!(lookup_str("cmd:status"), "0", "exit code 0");
  assert_eq!(
    lookup_str("cmd:bad"),
    "fail",
    "a failing command exits nonzero -> success == false"
  );

  // Blockable: with the opt-out env set, `output()` refuses (a Rhai error).
  unsafe { std::env::set_var("LATEXML_DISABLE_SHELL_ESCAPE", "1") };
  let block_cmd = if cfg!(windows) {
    r#"let c = Command("cmd"); c.args(["/C", "echo x"]); c.output();"#
  } else {
    r#"let c = Command("printf"); c.args(["%s", "x"]); c.output();"#
  };
  let blocked = load_script(block_cmd);
  unsafe { std::env::remove_var("LATEXML_DISABLE_SHELL_ESCAPE") };
  assert!(
    blocked.is_err(),
    "LATEXML_DISABLE_SHELL_ESCAPE must block output(), got {blocked:?}"
  );
  latexml_core::reset_thread_engine();
}

/// #321: `LookupDefinition(cs)` returns a proxy onto an installed definition;
/// `push<Hook>`/`unshift<Hook>` splice a trampolined hook onto its list — the
/// Rhai analog of BookML's `push(@{ $$def{afterDigest} }, sub{…})`. Perl mutates
/// the shared blessed def-hash in place; we clone the current front def, splice,
/// and re-install at `Scope::InPlace` (same-level; Perl `State.pm:175` 'inplace'),
/// so sequential pushes ACCUMULATE and `unshift` PREPENDS. Exercised here on the
/// digest path (the harness digests but builds no
/// Document — the construct path is covered end-to-end in `30_script_bindings`).
#[test]
fn lookup_definition_pushes_and_accumulates_digest_hooks() {
  fresh_state();
  // \dh: a plain constructor with NO afterDigest of its own. We append B, then
  // PREPEND A, then append C, and assert both accumulation and order via a
  // growing global string ("" for the first LookupString of an unset key).
  load_script(
    r#"
      DefConstructor("\\dh{}", "<ltx:text>#1</ltx:text>", #{ mode: "text" });
      AssignValue("dh:undef", if LookupDefinition("\\nope") == () { "unit" } else { "proxy" }, "global");
      let d = LookupDefinition("\\dh");
      d.pushAfterDigest(|| { AssignValue("dh:log", LookupString("dh:log") + "B", "global"); });
      d.unshiftAfterDigest(|| { AssignValue("dh:log", LookupString("dh:log") + "A", "global"); });
      d.pushAfterDigest(|| { AssignValue("dh:log", LookupString("dh:log") + "C", "global"); });
    "#,
  )
  .expect("LookupDefinition + push/unshift AfterDigest must load");
  assert_eq!(
    lookup_str("dh:undef"),
    "unit",
    "LookupDefinition of an undefined CS returns ()"
  );
  latexml_core::stomach::digest(mouth::tokenize_internal(r"\dh{X}")).expect("digest \\dh");
  // after_digest list is [A, B, C] (A prepended; B, C appended) → runs A,B,C.
  assert_eq!(
    lookup_str("dh:log"),
    "ABC",
    "pushed+unshifted afterDigest hooks accumulate and run in list order"
  );
  latexml_core::reset_thread_engine();
}

/// #321: the construct/body hook families exist only on `Constructor`. Pushing a
/// construct hook onto a `Primitive` (digest-only) must raise a clear script
/// error, not silently no-op (a `MathPrimitive`'s construct fields are dead too).
#[test]
fn lookup_definition_construct_hook_on_primitive_errors() {
  fresh_state();
  let r = load_script(
    r#"
      DefPrimitive("\\dprim{}", |stomach, x| { });
      LookupDefinition("\\dprim").pushAfterConstruct(|document| { });
    "#,
  );
  assert!(
    r.is_err(),
    "pushAfterConstruct on a Primitive must error (only DefConstructor has construct hooks), got {r:?}"
  );
  latexml_core::reset_thread_engine();
}

/// #320: `LaTeXMLVersion()` returns the running latexml-oxide version (Perl's
/// `$LaTeXML::VERSION`), which the top crate publishes to state as
/// `LATEXML_VERSION` at session init. A bare contrib test runs no conversion, so
/// we set the key directly and confirm the binding reads it back.
#[test]
fn latexml_version_binding_reads_published_version() {
  fresh_state();
  latexml_core::state::assign_value("LATEXML_VERSION", "0.7.5", Some(Scope::Global));
  load_script(r#"AssignValue("v:out", LaTeXMLVersion(), "global");"#)
    .expect("LaTeXMLVersion() must load");
  assert_eq!(
    lookup_str("v:out"),
    "0.7.5",
    "binding returns the published X.Y.Z version"
  );
  latexml_core::reset_thread_engine();
}

#[test]
fn m1_errors_are_clean() {
  fresh_state();
  assert!(load_script("DefMacro(\"\\\\x{}\", |a| a +").is_err());

  // A body that throws at RUN time degrades ITS OWN binding: it expands to
  // nothing and reports a clean `Error:`. It does NOT propagate an `Err`, which
  // would abort the whole conversion — the failure-isolation contract
  // (`wire.rs::contain`; before it, one throwing macro produced an EMPTY
  // document). Compare the load-time failure above, which correctly stays an
  // `Err`: there the package simply never installs.
  fresh_state();
  use latexml_core::common::error::{LogStatus, get_status};
  load_script(r#"DefMacro("\\boom{}", |gullet, x| { throw "kaboom"; });"#).expect("load");
  let before = get_status(LogStatus::Error);
  let expanded = gullet::do_expand(mouth::tokenize_internal(r"\boom{x}"))
    .expect("a throwing body must not abort the expansion");
  assert!(
    expanded.is_empty(),
    "a failed expansion must contribute nothing, got {expanded:?}"
  );
  assert!(
    get_status(LogStatus::Error) > before,
    "the failure must still be REPORTED, not silently swallowed"
  );
  latexml_core::reset_thread_engine();
}

/// The Package.pm calls the cheat sheet listed as the dialect's gaps, with Perl's names and meanings (CHEAT3): one
/// row per call, `(script, state key, value)`, and the Warnings the run must count.
#[test]
fn package_pm_gap_calls_mean_what_perl_does() {
  use latexml_core::common::error::{LogStatus, get_status};
  let rows: &[(&str, &str, &str)] = &[
    (
      r#"AssignValue("g:k", CleanIndexKey("  Foo  bar.;; "))"#,
      "g:k",
      "Foo  bar",
    ),
    (
      r#"AssignValue("g:k", CleanClassName(" é-x 1 "))"#,
      "g:k",
      "ex1",
    ),
    (r#"AssignValue("g:k", CleanBibKey(" A b "))"#, "g:k", "Ab"),
    (
      r#"AssignValue("g:k", NormalizeBibKey(" A b "))"#,
      "g:k",
      "ab",
    ),
    (
      r#"AssignValue("g:k", if defined(NormalizeBibKey("")) { "def" } else { "undef" })"#,
      "g:k",
      "undef",
    ),
    (r#"AssignValue("g:k", CleanURL(" a\\~{}b "))"#, "g:k", "a~b"),
    (
      r#"AssignValue("g:k", ComposeURL("http://x.org/", "p/q", "sec1"))"#,
      "g:k",
      "http://x.org/p/q#sec1",
    ),
    (
      r#"AssignValue("g:k", ComposeURL("http://x.org", "https://y.org/z"))"#,
      "g:k",
      "https://y.org/z",
    ),
    (
      r#"AssignValue("g:k", TrimmedCommaList(" a , b,c ").reduce(|s, x| s + "|" + x))"#,
      "g:k",
      "|a|b|c",
    ),
    (
      r#"let before = HasKeyVal("KV", "gfam", "gkey"); DefKeyVal("gfam", "gkey", "");
         AssignValue("g:k", `${before} ${HasKeyVal("KV", "gfam", "gkey")}`)"#,
      "g:k",
      "false true",
    ),
    (
      r#"AssignValue("g:k", DigestLiteral("a{b}c"))"#,
      "g:k",
      "abc",
    ),
    (
      r#"DeclareFontMap("GENC", ["x", "y", "z"]);
         AssignValue("g:k", FontDecode(1, "GENC") + FontDecodeString("\x02\x00", "GENC", false)
           + `${defined(FontDecode(-1, "GENC"))}`)"#,
      "g:k",
      "yzxfalse",
    ),
    // Perl's shorter forms: FontDecode($code) in the current font's encoding (OT1), FontDecodeString($s, $enc).
    (
      r#"DeclareFontMap("GENC", ["x", "y", "z"]);
         AssignValue("g:k", FontDecode(65) + FontDecodeString("\x02\x00", "GENC"))"#,
      "g:k",
      "Azx",
    ),
    (
      r#"DefConditionalI("\\ifgi", "{}", |a| ToString(a) == "y");
         AssignValue("g:k", UnTeX(Expand(TokenizeInternal("\\ifgi{y}Y\\else N\\fi\\ifgi{n}Y\\else N\\fi"))))"#,
      "g:k",
      "YN",
    ),
    (
      r#"DefRegisterI("\\greg", (), Dimension("3pt")); AssignValue("g:k", ToString(LookupRegister("\\greg")))"#,
      "g:k",
      "3.0pt",
    ),
    (
      r#"DeclareFontMap("GENC", ["x", (), "z"]);
         AssignValue("g:k", LoadFontMap("GENC").map(|c| if defined(c) { c } else { "-" }).reduce(|s, c| s + c, ""))"#,
      "g:k",
      "x-z",
    ),
    (
      r#"AssignValue("g:k", `${defined(LoadFontMap("GNONE"))}`)"#,
      "g:k",
      "false",
    ),
    (
      r#"AssignValue("g:k", Stringify(Tokens(T_CS("\\a"), T_LETTER("b"))) + Stringify(()))"#,
      "g:k",
      "Tokens[\\a,b]undef",
    ),
    (
      r#"AssignValue("g:k", `${CheckOptions("gop", ["a", "b"], #{a: 1})}`)"#,
      "g:k",
      "true",
    ),
    (
      r#"AssignValue("g:k", `${CheckOptions("gop", #{a: true, b: false}, #{a: 1})}`)"#,
      "g:k",
      "true",
    ),
    (
      r#"DefMacro("\\grp", |gullet| { let a = ReadParameters(gullet, "{}[]"); AssignValue("g:k", `${ToString(a[0])}|${defined(a[1])}`, "global"); Tokens() });
         Expand(TokenizeInternal("\\grp{xy}z"));"#,
      "g:k",
      "xy|false",
    ),
  ];
  for (script, key, expected) in rows {
    fresh_state();
    let warnings = get_status(LogStatus::Warning);
    load_script(script).unwrap_or_else(|e| panic!("{script}: {e}"));
    assert_eq!(lookup_str(key), *expected, "{script}");
    assert_eq!(
      get_status(LogStatus::Warning),
      warnings,
      "{script}: no Warning"
    );
  }
  // AfterAssignment puts the saved token back into the input, ahead of what follows.
  fresh_state();
  load_script(
    r#"AssignValue("afterAssignment", T_OTHER("Q"), "global");
       DefMacro("\\gaa", |gullet| { AfterAssignment(); Tokens() });"#,
  )
  .expect("load");
  let expanded = gullet::do_expand(mouth::tokenize_internal(r"\gaa X")).expect("expand");
  assert_eq!(expanded.untex(), "QX");
  assert!(latexml_core::state::lookup_value("afterAssignment").is_none());
  // CheckOptions Errors on a key not allowed, and answers false.
  fresh_state();
  let errors = get_status(LogStatus::Error);
  load_script(r#"AssignValue("g:k", `${CheckOptions("gop", ["a"], #{a: 1, c: 2})}`)"#)
    .expect("load");
  assert_eq!(
    (lookup_str("g:k").as_str(), get_status(LogStatus::Error)),
    ("false", errors + 1)
  );
  // With a label-mapping hook, MaybePeekLabel notes the label of a following `\label`, MaybeNoteLabel a given one.
  fresh_state();
  latexml_core::state::set_label_mapping_hook(Rc::new(|_, _, _| (None, None)));
  load_script(
    r#"RawTeX("\\def\\label#1{}");
       DefMacro("\\gpk", |gullet| { MaybePeekLabel(); Tokens() });"#,
  )
  .expect("load");
  gullet::do_expand(mouth::tokenize_internal(r"\gpk \label{p q}")).expect("expand");
  assert_eq!(lookup_str("PEEKED_LABEL"), "p_q");
  load_script(r#"MaybeNoteLabel("n m");"#).expect("load");
  assert_eq!(lookup_str("PEEKED_LABEL"), "n_m");
  // Deprecated Warns once per key; DocType Warns that no DTD is read, then registers its namespaces.
  fresh_state();
  let warnings = get_status(LogStatus::Warning);
  load_script(
    r#"Deprecated("gold", "0.8", "use gnew"); Deprecated("gold", "0.8", "use gnew");
       DocType("ltx:document", (), (), #{gdt: "http://example.org/gdt"});"#,
  )
  .expect("load");
  assert_eq!(get_status(LogStatus::Warning), warnings + 2);
  assert_eq!(
    latexml_core::common::model::get_document_namespace("gdt", true).as_deref(),
    Some("http://example.org/gdt")
  );
  latexml_core::reset_thread_engine();
}

/// The SHIPPED example binding must always load cleanly — pins
/// `docs/examples/sample.sty.rhai` against surface drift.
#[test]
fn shipped_example_loads() {
  fresh_state();
  let src = std::fs::read_to_string(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../docs/examples/sample.sty.rhai"
  ))
  .expect("read shipped example");
  let n = load_script(&src).expect("shipped example must load");
  assert!(
    n >= 15,
    "expected the full surface tour to install (got {n})"
  );
  latexml_core::reset_thread_engine();
}

/// The generated `.rhai` interface reference must match the live engine.
///
/// `API.md` is read back OUT of the engine (Rhai's `gen_fn_signatures`
/// reflections API), so it cannot drift from what is registered — adding a
/// `register_fn` without regenerating fails here. Regenerate with:
///
/// ```sh
/// UPDATE_API_DOC=1 cargo test -p latexml_contrib --lib api_reference_is_up_to_date
/// ```
#[test]
fn api_reference_is_up_to_date() {
  let engine = make_engine();
  // A return-type override naming a function that no longer exists would leave a
  // silent lie in the reference.
  let stale_overrides = api_doc::overrides_all_exist(&engine);
  assert!(
    stale_overrides.is_empty(),
    "api_doc::RETURN_OVERRIDES names functions the engine no longer registers: \
     {stale_overrides:?}"
  );
  // Every registered call must be documented — a link to its Rust counterpart,
  // or a written note where there is none. A new `register_fn` with neither
  // fails here rather than shipping an undocumented entry.
  let undocumented = api_doc::undocumented_names(&engine);
  assert!(
    undocumented.is_empty(),
    "these .rhai calls have no api_doc::DOCS entry — add a Doc::Rust link or a \
     Doc::Note description: {undocumented:?}"
  );
  let stale_docs = api_doc::stale_names(&engine);
  assert!(
    stale_docs.is_empty(),
    "api_doc::DOCS/HANDLE_DOCS documents calls the engine no longer registers: \
     {stale_docs:?}"
  );
  // One name registered on two handles is two different calls. A single
  // name-keyed entry would be shared between them, and can only describe one —
  // `setAttribute` was documented as `Document::get_node` before this check.
  let ambiguous = api_doc::ambiguous_names(&engine);
  assert!(
    ambiguous.is_empty(),
    "these .rhai calls share one api_doc::DOCS entry across different handles — \
     give each its own api_doc::HANDLE_DOCS entry: {ambiguous:?}"
  );
  let stale_gaps = api_doc::stale_gaps(&engine);
  assert!(
    stale_gaps.is_empty(),
    "api_doc::PERL_GAPS lists calls the engine now registers — move each to its DOCS entry's Mirror: \
     {stale_gaps:?}"
  );
  let unexplained = api_doc::gaps_without_reason();
  assert!(
    unexplained.is_empty(),
    "a lacking PERL_GAPS call needs its api_doc::GAP_REASONS entry (and a reason names a lacking call): \
     {unexplained:?}"
  );
  // The cheat sheet's Rust column names real macros: each must still be defined in the workspace.
  let defined = api_doc::workspace_macros();
  let undefined: Vec<&str> = api_doc::named_macros()
    .into_iter()
    .filter(|item| {
      !defined
        .iter()
        .any(|m| m.is_named(item.trim_end_matches('!')))
    })
    .collect();
  assert!(
    undefined.is_empty(),
    "api_doc's Mirror/PERL_GAPS Rust cells name macros no workspace crate defines: {undefined:?}"
  );
  // Every row fills its Perl and Rust cells: only a Rhai cell may be empty (a Perl call the dialect lacks).
  let cheatsheet = api_doc::generate_cheatsheet(&engine);
  let half_empty: Vec<&str> = cheatsheet
    .lines()
    .filter(|line| line.starts_with("| ") && !line.starts_with("| Perl |"))
    .filter(|line| {
      let unescaped = line.replace("\\|", "");
      let cells: Vec<&str> = unescaped.split('|').map(str::trim).collect();
      cells.get(1).is_none_or(|c| c.is_empty()) || cells.get(2).is_none_or(|c| c.is_empty())
    })
    .collect();
  for (file, generated) in [
    ("API.md", api_doc::generate(&engine)),
    ("CHEATSHEET.md", cheatsheet.clone()),
  ] {
    check_generated(file, &generated);
  }
  assert!(
    half_empty.is_empty(),
    "CHEATSHEET.md rows with an empty Perl or Rust cell (fill the Mirror): {half_empty:#?}"
  );
}

/// Every row of the checked-in API.md and CHEATSHEET.md tables has its header's columns: a `|` in a description
/// (a closure's `|gullet, x|`) is escaped, or GitHub splits the row into extra cells (RHAIH part 3).
#[test]
fn api_tables_keep_their_columns() {
  for file in ["API.md", "CHEATSHEET.md"] {
    let path = format!("{}/src/script_bindings/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("read the reference");
    let cells = |line: &str| line.replace("\\|", "").matches('|').count();
    let mut header = 0;
    let bad: Vec<&str> = text
      .lines()
      .filter(|line| {
        if !line.starts_with('|') {
          header = 0;
          return false;
        }
        if header == 0 {
          header = cells(line);
        }
        cells(line) != header
      })
      .collect();
    assert!(
      bad.is_empty(),
      "{file}: rows with a different column count: {bad:#?}"
    );
  }
}

/// Compare a generated reference with its file beside `API.md`; `UPDATE_API_DOC=1` rewrites it.
fn check_generated(file: &str, generated: &str) {
  let path = format!("{}/src/script_bindings/{file}", env!("CARGO_MANIFEST_DIR"));
  let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
  if generated != on_disk {
    if std::env::var("UPDATE_API_DOC").is_ok() {
      std::fs::write(&path, generated).expect("write the generated reference");
      return;
    }
    // Show the shape of the drift rather than a 200-line diff.
    let gen_lines: Vec<&str> = generated.lines().collect();
    let old_lines: Vec<&str> = on_disk.lines().collect();
    let added: Vec<&&str> = gen_lines
      .iter()
      .filter(|l| !old_lines.contains(l))
      .collect();
    let removed: Vec<&&str> = old_lines
      .iter()
      .filter(|l| !gen_lines.contains(l))
      .collect();
    panic!(
      "src/script_bindings/{file} is stale — the engine registers a different \
       surface than the reference documents.\n  added: {added:?}\n  removed: {removed:?}\n\
       Regenerate with: UPDATE_API_DOC=1 cargo test -p latexml_contrib --lib \
       api_reference_is_up_to_date"
    );
  }
}

/// #652 end-to-end through the REAL Rhai binding surface. A `.rhai` preamble
/// (as BookML emits) calls `RegisterNamespace` + `RelaxNGSchema` on a custom
/// schema whose target namespace is a bare default `ns=` — exactly how
/// `LaTeXML.rng` is written. The schema must load with correct namespaces: the
/// document root validates under the `ltx:` prefix and the primary namespace
/// becomes the default output namespace — NOT empty out with
/// `<ltx:document> isn't allowed in <#Document>`. Exercises the full path
/// Rhai fn → `select_relaxng_schema` → `Model::load_schema` → scan → distil →
/// namespace resolution, which the model-level `schema_load_tests` reach only
/// by calling the internals directly.
#[test]
fn rhai_relaxngschema_loads_default_ns_schema_with_namespaces() {
  use latexml_core::common::model::{self, LTX_NAMESPACE};
  fresh_state();
  model::initialize_model();

  let dir = std::env::temp_dir().join(format!("lxo652rhai_{}", std::process::id()));
  std::fs::create_dir_all(&dir).expect("mkdir");
  // dlmf as the DEFAULT namespace, NO xmlns:ltx — the LaTeXML.rng shape.
  std::fs::write(
    dir.join("bookmlschema.rng"),
    "<grammar xmlns=\"http://relaxng.org/ns/structure/1.0\" \
         ns=\"http://dlmf.nist.gov/LaTeXML\">\
       <start><ref name=\"document\"/></start>\
       <define name=\"document\"><element name=\"document\">\
         <zeroOrMore><ref name=\"para\"/></zeroOrMore></element></define>\
       <define name=\"para\"><element name=\"para\">\
         <attribute name=\"class\"/><text/></element></define>\
     </grammar>",
  )
  .expect("write rng");

  // Drive the ACTUAL Rhai functions the reporter's BookML .rhai uses.
  load_script(
    r#"
      RegisterNamespace("ltx", "http://dlmf.nist.gov/LaTeXML");
      RelaxNGSchema("bookmlschema");
    "#,
  )
  .expect("rhai load_script");

  // In a real run the load fires at document construction; drive it at our dir.
  model::load_schema(&[dir.to_str().unwrap()]).expect("load_schema");

  assert!(
    model::can_contain("#Document", "ltx:document"),
    ".rhai-selected default-ns schema root must validate under ltx: (#652)"
  );
  assert!(
    model::can_contain("ltx:document", "ltx:para"),
    "nested default-ns elements validate under ltx: too (#652)"
  );
  assert_eq!(
    model::get_document_namespace("", true).as_deref(),
    Some(LTX_NAMESPACE),
    "schema primary ns is the default output namespace (#652)"
  );
  let _ = std::fs::remove_dir_all(&dir);
}

/// An old-form body Warns `deprecated` once per binding per load, keyed by the binding its closure belongs to, not
/// the running script (none during digestion): two bindings → two Warnings; a second job on the same thread (a
/// long-lived worker) reloads them and Warns again.
#[test]
fn deprecated_hook_form_warns_once_per_binding_load() {
  use latexml_core::common::error::{LogStatus, get_status};
  fresh_state();
  let scripts = [
    r#"DefPrimitive("\\dpa{}", |x| { return; });"#,
    r#"DefPrimitive("\\dpb{}", |x| { return; });"#,
  ];
  for job in 0..2 {
    let warnings = get_status(LogStatus::Warning);
    for src in scripts {
      load_script(src).expect("load");
    }
    latexml_core::stomach::digest(mouth::tokenize_internal(r"\dpa{1}\dpb{2}\dpa{3}\dpb{4}"))
      .expect("digest");
    assert_eq!(get_status(LogStatus::Warning), warnings + 2, "job {job}");
  }
  latexml_core::reset_thread_engine();
}
