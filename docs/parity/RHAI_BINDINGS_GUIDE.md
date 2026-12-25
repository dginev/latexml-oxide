# Writing a Rhai binding: a guide for newcomers

[← docs/README.md](../README.md) · Reference: [`API.md`](../../latexml_contrib/src/script_bindings/API.md) (every call) ·
[`CHEATSHEET.md`](../../latexml_contrib/src/script_bindings/CHEATSHEET.md) (Perl | Rust | Rhai) · Design:
[`script_bindings_plan.md`](script_bindings_plan.md) · Examples: [`docs/examples/`](../examples/) · On the rustdoc site:
[interface](https://dginev.github.io/latexml-oxide/latexml_contrib/script_bindings/interface/index.html),
[cheat sheet](https://dginev.github.io/latexml-oxide/latexml_contrib/script_bindings/cheatsheet/index.html)

`API.md` is generated from the live engine and re-checked on every test run (`api_reference_is_up_to_date`), so it
cannot drift from what is registered; `cargo doc --workspace --open` renders it as
`latexml_contrib::script_bindings::interface` and the cheat sheet as `…::cheatsheet`, beside the Rust API. An empty
Rhai cell in the cheat sheet is a Perl call the dialect lacks.

A **binding** tells latexml-oxide what a LaTeX package or class means: which macros expand to what, which commands
build which XML. Perl LaTeXML writes them in Perl (`foo.sty.ltxml`); latexml-oxide compiles its own in Rust, and you
can add yours at runtime in **Rhai**, a small embedded scripting language, with no Rust toolchain and no recompile. The
dialect keeps Perl's names and argument forms, so a Perl binding translates almost line by line.

## Load a binding

Name the file after the package or class it binds, plus `.rhai`: `mypkg.sty.rhai`, `myclass.cls.rhai`. With
`mypkg.sty.rhai` beside `doc.tex`, which says `\usepackage{mypkg}`, run `latexml_oxide doc.tex --dest=doc.html` (or
`--dest=doc.xml` for the XML); every released binary reads `.rhai` bindings.

- Put it beside the document (or in a directory given with `--path=DIR`): `\usepackage{mypkg}` loads it. The `.rhai`
  file is searched **first**, so `article.cls.rhai` overrides the built-in `article` binding: it is the only binding
  loaded for that name, as Perl loads the first `.ltxml` its search path finds. Where the built-in binding stands in
  for a journal's class the paper ships (`lipics-v2021.cls`), the shipped copy is not read after yours either (#947).
  To have it read after all, end your binding with `InputDefinitions("lipics-v2021", #{type: "cls", noltxml: true})`.
- An archive input (`paper.zip`) or `--paranoid-input` loads no `.rhai` that lies in the source or output folder, or
  outside the folders the conversion reads, or is a link that leads out of its source, output or `--path` folder, with
  a Warning: put the script itself, under the name asked for, in a `--path` folder.
- Or load it for every document: `--preload=mypkg.sty` finds `mypkg.sty.rhai` the same way.
- A `.rhai` file is code: treat one that ships with a source tree as you would any untrusted program
  ([`../release/SAFETY.md`](../release/SAFETY.md) §H). Builds that want the capability gone entirely can use
  `--no-default-features` without `--features runtime-bindings`.

> **Coming from Perl LaTeXML?** A Perl `.sty.ltxml` / `.cls.ltxml` binding is
> **not** loaded — latexml-oxide has no Perl interpreter. Rewrite it as a
> `.sty.rhai` / `.cls.rhai` file: the common `Def…` entry points (`DefMacro`,
> `DefEnvironment`, `DefConstructor`, `DefPrimitive`, …) keep the same names and
> signatures, in Rhai syntax (doubled backslashes). For example, Perl
> `DefEnvironment('{nowrap}', "<ltx:block class='nowrap'>#body</ltx:block>")`
> becomes, verbatim minus the `use`/`1;` boilerplate,
> `DefEnvironment("{nowrap}", "<ltx:block class='nowrap'>#body</ltx:block>");`.

## The shape of a file

A binding file is a sequence of calls, read top to bottom when the package loads, as Perl reads a `.ltxml` file:

```rhai
DefMacro("\\hello{}", |gullet, name| Tokens([T_OTHER("("), name, T_OTHER(")")]));
DefConstructor("\\term{}", "<ltx:text class=\"term\">#1</ltx:text>", #{ enterHorizontal: true });
```

- **Backslashes double** in Rhai strings: `"\\hello"`, as in Perl's double-quoted strings (Perl's `'\hello'` single
  quotes have no Rhai equivalent).
- **A string names a control sequence** wherever Perl takes a CS (`Let("\\a", "\\b")`), as Perl's `T_CS('\a')` would.
- **Option hashes are maps:** Perl's `DefMath('\sum', "∑", role => 'SUMOP')` is
  `DefMath("\\sum", "∑", #{ role: "SUMOP" })`. A key Perl does not accept is an `Error:misdefined`.
- **Scopes** are strings, as Perl's: `AssignValue("k", v, "global")`; no scope means local.
- **The I-forms** take the control sequence apart from its parameters, as Perl's: `DefMacroI`, `DefPrimitiveI` and
  `DefConstructorI` take a `Token` or a name (`"\\csname x y\\endcsname"`, or one character for an active one), a
  parameter spec (`"{}[]"`) or `()`, the body or `()`, then the option map:
  `DefMacroI(T_CS("\\foo"), "{}", |gullet, x| Tokens(x, x))`.

## Values

| Rhai | Perl | build it with |
|---|---|---|
| `Token` | `LaTeXML::Core::Token` | `T_CS("\\relax")`, `T_LETTER("a")`, `T_OTHER("(")`, `T_SPACE()`, `T_BEGIN()`, `T_END()` |
| `Tokens` | `LaTeXML::Core::Tokens` | `Tokens(t1, t2)` (up to four) or `Tokens([..])`; `Tokenize("TeX source")`; `Explode("text")` |
| `Number`, `Dimension`, `Glue`, `MuGlue` | the `Common::` value classes | `Number(5)`, `Dimension("3pt")`, `Glue("1pt plus 2fil")`, `MuGlue("3mu")` |
| string, int, bool, array, map | Perl's scalars, lists and hashes | Rhai literals |
| `()` | `undef` | a missing value: an absent optional argument, an unset `LookupValue` |

`T_CS` and every `T_*` return one `Token`; `Tokens` only where Perl builds a list. Perl's accessors are methods: `tokens.unlist()` (an array of
`Token`s), `token.getCatcode()`, `token.getString()`, `token.getCSName()`. `Box("text")` and `List([box, box])` build
boxes for a primitive to return, `box.getFont()` and a hook's `whatsit.getFont()` read a `Font`; `IfCondition("\\iffoo")`
is a conditional's truth. `ToString(v)` is Perl's
`ToString`: the TeX source of Tokens, the text of a value (`"3.0pt"`). The value handles carry Perl's methods and
arithmetic (`d * 2`, `g.add(Glue("1pt"))`, `d > Dimension("5pt")`); `LookupRegister("\\parskip")` returns one. Glue
arithmetic is TeX's `\advance` (the higher fill order wins), where Perl's Glue.pm differs
(OXIDIZED_DESIGN_DIVERGENCES #1030).

## Closures: the Perl form

A body is a closure. It receives what Perl's `sub` receives in `@_`, in that order, and you **name each one**:

| definer | Perl | Rhai |
|---|---|---|
| `DefMacro` | `sub { my ($gullet, $x) = @_; … }` | `\|gullet, x\| …` (each argument is `Tokens`; return `Tokens` or a string of TeX) |
| `DefPrimitive` | `sub { my ($stomach, $x) = @_; … }` | `\|stomach, x\| …` |
| `DefConstructor` | `sub { my ($document, $x, %props) = @_; … }` | `\|document, x, props\| …` (`props`, Perl's `%props` as a map, may be left off) |
| `DefParameterType` reader | `sub { my ($gullet) = @_; … }` | `\|gullet\| gullet.readArg()` |
| `reversion`, `sizer` | `sub { my ($whatsit, …) = @_; … }` | `\|whatsit, …\| …` |
| `beforeDigest`, `beforeDigestEnd` | `sub { my ($stomach) = @_; … }` | `\|stomach\| …` (or `\|\| …`) |
| `afterDigest`, `afterDigestBegin`, `afterDigestBody` | `sub { my ($stomach, $whatsit) = @_; … }` | `\|stomach, whatsit\| …` |
| `properties` | `sub { my ($stomach, $x) = @_; … }` | `\|stomach, x\| …` (each argument as `whatsit.getArg` gives it) |

A closure is read as the Perl form when it declares the handle **and** every argument (`|gullet, x|`). With fewer
parameters it is the older form (arguments only, as strings), which works in 0.8.0, is removed in the next release,
and Warns `Warning:deprecated` naming the fix; name an unused argument with a leading underscore (`|gullet, _x|`).
A macro with no parameters takes `|gullet|` and reads its own arguments (`gullet.readArg()`, `gullet.readOptional()`), as Perl's
`$gullet->readArg`. A primitive's or a parameter type's `afterDigest` receives the stomach alone, as Perl's (there
is no whatsit). A definition's `beforeDigest` or `afterDigest` hook returns what Perl's does: `()` (end it with
`return;`), a box (`Digest(…)`) or an array of boxes, which are kept: a `beforeDigest`'s before the command's own
boxes, an `afterDigest`'s after them, as Perl's. A parameter type's hooks run for effect only; their value is
ignored, as Perl's. A `properties` map may hold closures
(`#{ kind: |stomach, x| … }`), each called with the same arguments, as Perl calls a CODE value. The `stomach` handle
has Perl's `getGullet()`, `bgroup()`, `egroup()`, `begingroup()`, `endgroup()`, `beginMode(mode[, noframe])`,
`endMode(mode[, noframe])`, `enterHorizontal()` and `leaveHorizontal()`.

## Truth, `()` and strings

- **Perl's truthiness is `!!v`** (and `!v` is `unless`): `()`, `""`, `"0"`, `0` and `0.0` are false; every Token,
  Tokens (even empty), value handle, array and map is true, as Perl's objects are. To test a list's text, test
  `!!ToString(x)`.
- **`defined(v)`** is Perl's `defined`: false only for `()`. An absent optional argument is `()`:
  `if defined(opt) { … }`.
- **`()` compares equal to `""`** in either order, as Perl's `undef eq ''`, with a once-per-load deprecation Warning:
  write `defined(v)` or `!v`. Rhai's `switch` matches by type, so its `"" =>` case never matches `()`.
- **Compare text with `ToString`:** `ToString(x) == "abc"`. Comparing a Tokens or a value handle with a string directly
  still works and Warns once per load.

## Diagnostics

`Warn(category, object, message)`, `Error(…)`, `Info(…)` and `Fatal(…)` are Perl's (also Perl's `(category, object, (),
message, details…)` form), with the same severities: a
`Fatal` fails the conversion, an `Error` marks the output as likely wrong, a `Warning` notes a recovered problem.
A `Fatal` stops reading the document where it is raised: nothing after it is digested, but what was digested before it
is still built, post-processed and written, and the run ends as failed (`Conversion failed: … fatal error`, a non-zero
exit status). A Fatal the engine raises behaves the same way. Perl's `latexmlc` does likewise — after a Fatal it finishes
digestion with the boxes made so far and still writes them (`LaTeXML.pm` `convert`), though it keeps less than we do
([OXIDIZED_DESIGN_DIVERGENCES #251](OXIDIZED_DESIGN_DIVERGENCES.md)) — while plain `latexml` writes nothing. So the page
you get is partial: check the exit status, or the `Fatal:` lines in the log, before you use it.
A Rhai error in a body (a `throw`, a typo'd function) is reported as an `Error:script:` naming the binding, and that
binding contributes nothing; the conversion goes on.

Every such record names the `.rhai` file: its first locator is the line and column there, the second the TeX site;
a failure inside script functions then lists each call it passed through (`in call to function 'helper' (line 5,
position 3)`), innermost first.
Types read as Rhai's (`string`, `int`, `float`, `bool`, `array`, `map`), so a misspelled or mistyped call reads
`Function not found: NewCounter (int)`. A failure while the file loads is one `Error:script:<file>.rhai`: a syntax
error loads nothing; a run error keeps what the statements before it defined and skips the rest, and the package
counts as loaded either way (its raw `.sty`/`.cls` is not read instead). A `Fatal(…)` is located the same way. Each
external program a binding runs (`Command(…).output()`) is named by an `Info:script:Command` line.

## Migrating from the deprecated names

Each old name works in 0.8.0 and is removed in the next release; it Warns `Warning:deprecated` once per binding load,
naming its replacement:

| old | new |
|---|---|
| `assign_value(k, v)`, `assign_global(k, v)`, `AssignString`/`AssignNumber`/`AssignBool` | `AssignValue(k, v[, scope])` |
| `lookup_value(k)` | `LookupValue(k)` |
| `AssignMeaning(cs, "\\other")` (a string meaning) | `Let(cs, other[, scope])`, or `AssignMeaning(T_CS(cs), LookupDefinition(other))` |
| `whatsit` (the global), `whatsit.argString(n)`, `whatsit.propertyString(k)` | the hook's `whatsit` argument, `whatsit.getArg(n)`, `whatsit.getProperty(k)` |
| `document.getProperty(k)`, `document.getProperties()` in a constructor body | the body's trailing properties map |
| `DefAccent(cs, combining, standalone, true)` | `DefAccent(cs, combining, standalone, #{below: true})` |
| a body naming only its arguments (`\|x\|`) | the Perl form (`\|gullet, x\|`) |
| a hook naming only its whatsit or arguments (`afterDigest: \|whatsit\|`, `properties: \|x\|`) | the Perl form (`\|stomach, whatsit\|`, `\|stomach, x\|`) |
| `value == "string"`, `() == ""` | `ToString(value) == "string"`, `defined(value)` / `!!value` |
| `value.is_empty()`, `value.len()` (of the string a value used to be) | `!defined(value)` or `ToString(value).is_empty()`, `ToString(value).len()` |
| a digest hook or a primitive body ending in a value that is not a box (a string, a number; `\|\| RefStepCounter("c")`) | end it with `return;`, or return the boxes it should print |
| `CounterValue(c) + 1`, `0 < CounterValue(c)`, `roman(CounterValue(c))` (an int before) | `CounterValue(c).valueOf() + 1` — it returns a Number, as Perl's |
| `document.setAttribute(key, value)` (the current node) | `document.setAttribute(node, key, value)`, e.g. `document.getNode()` |

`node.getAttribute(k)` of an absent attribute is `()`, as XML::LibXML's undef: test it with `defined(…)`.

## Worked examples

Each file under [`docs/examples/`](../examples/) is a binding with a document using it; CI converts every pair with no
Error or Warning and checks the output (`30_script_bindings::docs_examples_convert_clean`):

- [`macros.sty.rhai`](../examples/macros.sty.rhai): `DefMacro` with Tokens, an optional argument, gullet reads.
- [`constructors.sty.rhai`](../examples/constructors.sty.rhai): `DefConstructor` as a template and as a closure,
  properties, an environment.
- [`registers.sty.rhai`](../examples/registers.sty.rhai): `DefRegister`, typed values, `AssignRegister`.
- [`sample.sty.rhai`](../examples/sample.sty.rhai): a tour of the wider surface (options, counters, keyvals, math,
  rewrites, definition hooks).
