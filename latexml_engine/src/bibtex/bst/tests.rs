use super::{limits::Reads, *};

const STYLE_START: &str = "ENTRY {title}{}{}\nREAD\n";

fn run_style(style: &str, bib: &[u8], cites: &[&str]) -> Result<Vec<u8>, Limit> {
  let cites: Vec<String> = cites.iter().map(|key| key.to_string()).collect();
  let (style, sources) = (Style::parse(style.as_bytes()), [bib.to_vec()]);
  let mut budget = Budget::new(Limits::default());
  let entries = database::read(&sources, &cites, &style, &mut budget)?;
  run::run(&style, entries, &mut budget).map(|output| output.text.bytes().to_vec())
}

fn listing_within(
  style: &str,
  bib: &[u8],
  cites: &[&str],
  limits: Limits,
) -> Result<Option<Listing>, Limit> {
  let cites: Vec<String> = cites.iter().map(|key| key.to_string()).collect();
  listing(
    &Style::parse(style.as_bytes()),
    &[bib.to_vec()],
    &cites,
    &mut Budget::new(limits),
  )
}

fn listing_of(style: &str, bib: &[u8], cites: &[&str]) -> Listing {
  listing_within(style, bib, cites, Limits::default())
    .expect("the style ends")
    .expect("a list")
}

/// Every built-in function over names, accents and numbers; the `.bbl` is bibtex(1)'s own (TeX Live 2025).
#[test]
fn builtins_write_what_bibtex_writes() {
  let bbl = run_style(
    include_str!("testdata/builtins.bst"),
    include_bytes!("testdata/builtins.bib"),
    &["two", "one"],
  )
  .expect("the style ends");
  assert_eq!(
    String::from_utf8_lossy(&bbl),
    include_str!("testdata/builtins.bbl")
  );
}

/// What a style that runs `body` once and then lists its entries is stopped by.
fn stopped_by(body: &str, limits: Limits) -> Option<Limit> {
  let style = format!(
    r#"{STYLE_START}FUNCTION {{f}} {{ {body} }}
FUNCTION {{item}} {{ "\bibitem{{" cite$ * "}}" * write$ newline$ }}
EXECUTE {{f}} ITERATE {{item}}
"#
  );
  listing_within(&style, b"@misc{a, title={Al Zed}}", &["a"], limits).err()
}

/// The same with the limits a document has.
fn stopped(body: &str) -> Option<Limit> { stopped_by(body, Limits::default()) }

#[test]
fn a_style_ends_within_its_steps() {
  let loops = "{ #1 } { skip$ } while$";
  let steps = |steps| Limits { steps, ..Limits::default() };
  assert_eq!(stopped_by(loops, steps(1_000)), Some(Limit::Steps));
  // (a long string counts as the steps its bytes take, and the style's own bytes count)
  assert_eq!(stopped_by("skip$", steps(1_000)), None);
  let long = format!("\"xxxxxxxx\" {} pop$", "duplicate$ * ".repeat(10));
  assert_eq!(stopped_by(&long, steps(1_000)), Some(Limit::Steps));
  let source = format!("skip$ {}", " ".repeat(1_000));
  assert_eq!(stopped_by(&source, steps(1_000)), Some(Limit::Steps));
}

/// The entries' own citations add works run after run: the runs share the steps, and are counted.
#[test]
fn reruns_share_one_budget() {
  let bib: String = (0..30)
    .map(|i| format!("@misc{{k{i}, title={{See \\cite{{k{}}}}}}}\n", i + 1))
    .collect();
  let style = format!(
    r#"{STYLE_START}FUNCTION {{item}} {{ "\bibitem{{" cite$ * "}}" * write$ newline$ }} ITERATE {{item}}"#
  );
  let list = |limits| listing_within(&style, bib.as_bytes(), &["k0"], limits);
  let (default, small) = (Limits::default, 3_000);
  let whole = list(default()).expect("the chain ends").expect("a list");
  assert_eq!(whole.keys.len(), 30);
  assert_eq!(list(Limits { reruns: 10, ..default() }), Err(Limit::Reruns));
  assert_eq!(
    list(Limits { steps: small, ..default() }),
    Err(Limit::Steps)
  );
  let one = listing_within(&style, bib.as_bytes(), &["k29"], Limits {
    steps: small,
    ..default()
  });
  assert_eq!(one.expect("one run ends").expect("a list").keys, ["k29"]);
}

/// The lists of a document share its steps: sixty looping ones took three minutes.
#[test]
fn a_document_s_lists_share_one_budget() {
  let style = format!("{STYLE_START}ITERATE {{cite$}}");
  let style = Style::parse(style.as_bytes());
  let bib = [b"@misc{a, title={T}}".to_vec()];
  let mut budget = Budget::new(Limits {
    steps: 1_000,
    ..Limits::default()
  });
  let lists = (0..100).map(|_| listing(&style, &bib, &["a".to_string()], &mut budget));
  let made = lists.take_while(|list| *list == Ok(None)).count();
  assert!((2..100).contains(&made), "{made}");
}

/// A work the `.bib`s lack costs steps too: the keys are looked at again in every rerun.
#[test]
fn a_cited_key_costs_steps() {
  let keys: Vec<String> = (0..100).map(|i| format!("k{i}")).collect();
  let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
  let style = format!("{STYLE_START}ITERATE {{cite$}}");
  let steps = Limits {
    steps: 1_000,
    ..Limits::default()
  };
  assert_eq!(listing_within(&style, b"", &keys, steps), Err(Limit::Steps));
}

/// The tokens TeX may read: some for the document, some for each head, up to a last; the lists share them.
#[test]
fn the_tokens_of_the_heads_are_bounded() {
  let mut budget = Budget::new(Limits {
    reads: Reads {
      document: 100,
      head:     10,
      most:     150,
    },
    ..Limits::default()
  });
  assert_eq!(budget.reads_for(2), 120);
  budget.note_reads(110);
  assert_eq!(budget.reads_for(1), 20);
  assert_eq!(budget.reads_for(1_000), 40);
  budget.note_reads(1_000);
  assert_eq!(budget.reads_for(1), 0);
}

#[test]
fn the_stack_and_the_calls_are_bounded() {
  assert_eq!(stopped("{ #1 } { #1 } while$"), Some(Limit::Stack));
  let depth = Limits { depth: 3, ..Limits::default() };
  let nested = "#1 { #1 { #1 { #1 { skip$ } 'skip$ if$ skip$ } 'skip$ if$ skip$ } 'skip$ if$ skip$ } 'skip$ if$ skip$";
  assert_eq!(stopped_by(nested, depth), Some(Limit::Depth));
  assert_eq!(stopped(nested), None);
}

#[test]
fn a_string_is_bounded() {
  assert_eq!(
    stopped("\"xxxxxxxx\" { #1 } { duplicate$ * } while$"),
    Some(Limit::Size)
  );
  // (`format.name$` stops while it builds: 40 times the name's 7 characters)
  let string = |string| Limits { string, ..Limits::default() };
  let names = format!(
    "\"Al Zedxxx\" #1 \"{}\" format.name$ pop$",
    "{ll}".repeat(40)
  );
  assert_eq!(stopped_by(&names, string(200)), Some(Limit::Size));
  assert_eq!(stopped_by(&names, string(300)), None);
  // a `@string` doubled again and again
  let bib = b"@string{a={xxxxxxxx}}@string{a=a#a}@string{a=a#a}@string{a=a#a}@misc{a, title=a}";
  let style = format!("{STYLE_START}ITERATE {{cite$}}");
  assert_eq!(
    listing_within(&style, bib, &["a"], string(50)),
    Err(Limit::Size)
  );
}

/// What a style wrote, its variables and the entries' fields stay in memory together.
#[test]
fn text_in_memory_is_bounded() {
  let text = |text| Limits { text, ..Limits::default() };
  assert_eq!(
    stopped_by(
      "{ #1 } { \"abcdefgh\" write$ newline$ } while$",
      text(1_000)
    ),
    Some(Limit::Size)
  );
  assert_eq!(
    stopped_by("{ #1 } { \"abcdefgh\" write$ } while$", text(1_000)),
    Some(Limit::Size)
  );
  // (a line's end alone)
  let lines = Limits { steps: 100_000, ..text(1_000) };
  assert_eq!(
    stopped_by("{ #1 } { newline$ } while$", lines),
    Some(Limit::Size)
  );
  // (as many bytes, none of them kept)
  let dropped =
    "\"xxxxxxxx\" #400 { duplicate$ #0 > } { swap$ duplicate$ pop$ swap$ #1 - } while$ pop$ pop$";
  assert_eq!(stopped_by(dropped, text(1_000)), None);
  let bib = b"@misc{a, title={xxxxxxxxxxxxxxxxxxxx}}@misc{b, title={xxxxxxxxxxxxxxxxxxxx}}";
  let style = format!("{STYLE_START}ITERATE {{cite$}}");
  assert_eq!(
    listing_within(&style, bib, &["*"], text(30)),
    Err(Limit::Size)
  );
}

/// What LaTeX reads of a style's output: no more heads than entries, and a bounded text round them.
#[test]
fn heads_are_bounded() {
  let many = r#"#2 { duplicate$ #0 > } { "\bibitem{b}" write$ newline$ #1 - } while$ pop$"#;
  assert_eq!(stopped(many), Some(Limit::Entries));
  let long = format!("\"{}\" write$ newline$", "x".repeat(1_000));
  assert_eq!(stopped(&long), None);
  let heads = Limits {
    heads: 1_000,
    ..Limits::default()
  };
  assert_eq!(stopped_by(&long, heads), Some(Limit::Size));
}

/// Entries times what the style declares: a small `.bst` over a small `.bib` made gigabytes.
#[test]
fn entries_times_slots_are_bounded() {
  let style = "ENTRY {title f1 f2 f3}{n}{s t}\nREAD\nITERATE {cite$}";
  let bib: String = (0..40)
    .map(|i| format!("@misc{{k{i}, title={{T}}}}\n"))
    .collect();
  let list = |cite, slots| {
    listing_within(style, bib.as_bytes(), &[cite], Limits {
      slots,
      ..Limits::default()
    })
  };
  assert_eq!(list("*", 1_000), Err(Limit::Entries));
  assert_eq!(list("*", 2_000), Ok(None));
  assert_eq!(list("k1", 1_000), Ok(None));
}

#[test]
fn a_style_too_long_is_not_read() {
  let mut style = format!("{STYLE_START}ITERATE {{cite$}}\n");
  style.push_str(&" ".repeat(Limits::SOURCE));
  assert_eq!(
    listing_within(&style, b"", &[], Limits::default()),
    Err(Limit::Size)
  );
}

/// A brace of a `format.name$` pattern without its partner; the answers are bibtex(1)'s.
#[test]
fn unbalanced_name_patterns_print_what_bibtex_prints() {
  for (pattern, printed) in [
    ("{ff{}", ""),
    ("{ff}{ll{}", "Al"),
    ("a}b{ff}", "abAl"),
    ("~{}", "~"),
    ("~~{}", "~"),
  ] {
    let body = format!(
      "{STYLE_START}FUNCTION {{f}} {{ \"Al Zed\" #1 \"{pattern}\" format.name$ \".\" * write$ }}\nEXECUTE {{f}}\n"
    );
    let bbl = run_style(&body, b"", &[]).expect("the style ends");
    assert_eq!(
      String::from_utf8_lossy(&bbl),
      format!("{printed}.\n"),
      "{pattern}"
    );
  }
}

#[test]
fn a_substring_from_the_least_number_is_empty() {
  let style = format!(
    "{STYLE_START}FUNCTION {{f}} {{ \"abc\" #-2147483648 #9 substring$ \".\" * write$ }}\nEXECUTE {{f}}\n"
  );
  assert_eq!(run_style(&style, b"", &[]), Ok(b".\n".to_vec()));
}

/// More entry variables than 16 bits count.
#[test]
fn many_entry_variables_are_told_apart() {
  let names: String = (0..70_000).map(|i| format!("e{i} ")).collect();
  let style = format!(
    r#"ENTRY {{title}}{{}}{{{names}}}
READ
FUNCTION {{f}} {{ title 'e65535 := "x" 'e69999 := e65535 'sort.key$ := }}
FUNCTION {{item}} {{ "\bibitem[" e65535 * e69999 * "]{{" * cite$ * "}}" * write$ newline$ }}
ITERATE {{f}} SORT ITERATE {{item}}
"#
  );
  let list = listing_of(&style, b"@misc{a, title={T}}@misc{b, title={B}}", &[
    "a", "b",
  ]);
  assert_eq!(list.tex, "\\bibitem[Bx]{b}\n\n\\bibitem[Tx]{a}\n\n");
}

/// A key's own `%` is a character of it, also where the comment it would open swallows the key's brace.
#[test]
fn a_percent_in_a_key_is_a_character() {
  let style = format!(
    r#"{STYLE_START}FUNCTION {{item}} {{ "\bibitem{{" cite$ * "}}" * write$ newline$ "x" write$ newline$ }} ITERATE {{item}}"#
  );
  let bib = "@misc{%, title={A}}@misc{é%, title={B}}@misc{10.1%2Fx, title={C}}";
  let list = listing_of(&style, bib.as_bytes(), &["*"]);
  assert_eq!(list.keys, ["%", "é%", "10.1%2Fx"]);
  assert_eq!(
    list.tex,
    "\\bibitem{\\%}\n\n\\bibitem{é\\%}\n\n\\bibitem{10.1\\%2Fx}\n\n"
  );
}

/// The key and the label are the style's, the text is left out; a field's `%` is a character, a style's own is a
/// comment; the list ends as the style ends it.
#[test]
fn heads_leave_the_entries_text_out() {
  let style = format!(
    "{STYLE_START}{}",
    r#"
FUNCTION {f} { "\bibitem[" title * "%" * write$ newline$ "  (2000)]{" cite$ * "}" * write$ newline$
  "Text \bibitem of the entry." write$ newline$ }
FUNCTION {b} { "\newcommand{\q}{\begin{quote}x\end{quote}}\begin{mybib}{9}" write$ newline$ }
FUNCTION {e} { "\end{mybib}\stop" write$ newline$ }
EXECUTE {b} ITERATE {f} EXECUTE {e}
"#
  );
  let list = listing_of(&style, b"@misc{a, title={100% T}}@misc{b, title={B}}", &[
    "b", "a",
  ]);
  assert_eq!(list.keys, ["b", "a"]);
  assert_eq!(
    list.tex,
    "\\newcommand{\\q}{\\begin{quote}x\\end{quote}}\\begin{mybib}{9}\n\\bibitem[B(2000)]{b}\n\n\\bibitem[100\\% \
     T(2000)]{a}\n\n\\end{mybib}\\stop\n"
  );
}

/// BibTeX counts bytes: `#3 text.prefix$` of `ÅÅb` ends inside the second letter, printed whole
/// (OXIDIZED_DESIGN_DIVERGENCES #1578). A Latin-1 `.bib` holds a letter a byte.
#[test]
fn a_letter_cut_in_half_is_whole() {
  let style = format!(
    "{STYLE_START}{}",
    r#"
FUNCTION {f} { "\bibitem[" title #3 text.prefix$ * "]{" * cite$ * "}" * write$ newline$ }
ITERATE {f}
"#
  );
  let list = listing_of(&style, "@misc{a, title={ÅÅb}}".as_bytes(), &["a"]);
  assert_eq!(list.tex, "\\bibitem[ÅÅ]{a}\n\n");
  let list = listing_of(&style, b"@misc{a, title={\xC5\xD6bc}}", &["a"]);
  assert_eq!(list.tex, "\\bibitem[ÅÖb]{a}\n\n");
}

/// A work an entry's note cites is listed, and one the style leaves out is named (IEEEtran.bst's control entry).
#[test]
fn a_cited_field_lists_its_work_and_a_control_entry_is_silent() {
  let style = format!(
    "{STYLE_START}{}",
    r#"
FUNCTION {control} { skip$ }
FUNCTION {default.type} { "\bibitem{" cite$ * "}" * write$ newline$ }
ITERATE {call.type$}
"#
  );
  let bib =
    b"@misc{a, title={See \\cite{b}}}@misc{b, title={B}}@misc{c, title={C}}@control{x, title={}}";
  let list = listing_of(&style, bib, &["x", "a"]);
  assert_eq!(
    (list.keys, list.silent),
    (vec!["a".to_string(), "b".to_string()], vec![
      "x".to_string()
    ])
  );
}

/// The titles a style prints, in its case where that is another: what it cuts or drops stays as entered, of two prints the
/// one that holds more counts, then the last.
#[test]
fn titles_have_the_case_the_style_prints() {
  let title = |body: &str, title: &str| {
    let style = format!(
      r#"{STYLE_START}FUNCTION {{item}} {{ "\bibitem{{" cite$ * "}}" * write$ newline$ {body} newline$ }} ITERATE {{item}}"#
    );
    let titles = listing_of(
      &style,
      format!("@misc{{a, title={{{title}}}}}").as_bytes(),
      &["a"],
    )
    .titles;
    let text = |(key, title): (_, Option<Vec<u8>>)| {
      (key, title.map(|t| String::from_utf8(t).expect("UTF-8")))
    };
    titles.into_iter().map(text).collect::<Vec<_>>()
  };
  let of_a = |title: &str| vec![("a".to_string(), Some(title.to_string()))];
  let lower = r#"title "l" change.case$ write$"#;
  let upper = r#"title "u" change.case$ write$"#;
  assert_eq!(title(lower, "Ab {Cd} Ö E"), of_a("ab {Cd} Ö e"));
  assert_eq!(title("title write$", "Ab Cd"), [("a".to_string(), None)]);
  assert_eq!(title(r#"title "l" change.case$ pop$"#, "Ab Cd"), []);
  // (a part of it, its first letter apart, a part before the whole)
  assert_eq!(
    title(r#"title #3 #9 substring$ "u" change.case$ write$"#, "Ab cd"),
    of_a("Ab CD")
  );
  let apart = r#"title #1 #1 substring$ title #2 #99 substring$ "u" change.case$ * write$"#;
  assert_eq!(title(apart, "ab cd"), of_a("aB CD"));
  let label = format!(r#"title #2 text.prefix$ "u" change.case$ write$ " " write$ {lower}"#);
  assert_eq!(title(&label, "ab Cd"), of_a("ab cd"));
  assert_eq!(title(&format!("{lower} {upper}"), "Ab Cd"), of_a("AB CD"));
  // (a label's few letters are no print of it)
  assert_eq!(
    title(r#"title #2 text.prefix$ "u" change.case$ write$"#, "Ab Cd"),
    []
  );
  // (another text of the title's letters is none of it)
  assert_eq!(
    title(r#"title purify$ "u" change.case$ write$"#, "a-bcd {\\oe}c"),
    of_a("A-BCD {\\OE}C")
  );
}

/// The works a style heads with their `key`: behind the head, a `cite$` written again or words of the style's own; not
/// where it only labels them by it, cuts it or prints it later.
#[test]
fn the_key_heads_an_entry_where_the_style_prints_it_first() {
  let keyed = |label: &str, body: &str| {
    let style = format!(
      r#"ENTRY {{key title}}{{}}{{}} READ FUNCTION {{item}} {{ "\bibitem[" {label} * "]{{" * cite$ * "}}" * write$ newline$ {body} newline$ }} ITERATE {{item}}"#
    );
    let bib = b"@misc{K1, key={Keyed 100\\% \xc3\x96}, title={T}}@misc{none, title={Keyed}}";
    listing_of(&style, bib, &["K1", "none"]).keyed
  };
  let (label, cut) = ("key #3 text.prefix$", r#"key #3 text.prefix$ write$"#);
  assert_eq!(keyed(label, "key write$ title write$"), ["K1"]);
  assert_eq!(keyed("key", "title write$"), [] as [&str; 0]);
  assert_eq!(
    keyed(
      "cite$ #1 text.prefix$",
      r#""\x{" cite$ * "} in " * write$ key write$"#
    ),
    ["K1"]
  );
  assert_eq!(keyed(label, "title write$ key write$"), [] as [&str; 0]);
  assert_eq!(keyed(label, cut), [] as [&str; 0]);
}

/// Two entries that take one title from their `crossref` parent, behind a cited work the `.bib` lacks: each has its own,
/// as has each its field's text (`text.prefix$` cuts the `é`).
#[test]
fn a_crossref_title_is_the_entry_s_own() {
  let style = r#"ENTRY {title}{}{}
READ
FUNCTION {head} { "\bibitem[" title #1 text.prefix$ * "]{" * cite$ * "}" * write$ newline$ }
FUNCTION {low} { head title "l" change.case$ write$ newline$ }
FUNCTION {up} { head title "u" change.case$ write$ newline$ }
ITERATE {call.type$}"#;
  let bib = "@low{a, crossref={p}}@up{b, crossref={p}}@misc{p, title={éa Bc}}";
  let list = listing_of(style, bib.as_bytes(), &["gone", "a", "b"]);
  assert_eq!(list.tex, "\\bibitem[é]{a}\n\n\\bibitem[é]{b}\n\n");
  assert_eq!(list.titles, [
    ("a".to_string(), Some("éa bc".into())),
    ("b".to_string(), Some("éA BC".into()))
  ]);
}

/// The titles handed over are bounded with the text TeX reads, and the copies of an inherited field with the `.bib`'s.
#[test]
fn titles_are_bounded() {
  let long = "A".repeat(1_000);
  let children: String = (0..40)
    .map(|i| format!("@misc{{k{i}, crossref={{p}}}}"))
    .collect();
  let bib = format!("{children}@misc{{p, title={{{long}}}}}");
  let list = |body: &str, limits| {
    let style = format!(
      r#"{STYLE_START}FUNCTION {{f}} {{ "\bibitem{{" cite$ * "}}" * write$ newline$ {body} }} ITERATE {{f}}"#
    );
    listing_within(&style, bib.as_bytes(), &["*"], limits)
  };
  let (lower, default) = (r#"title "l" change.case$ write$ newline$"#, Limits::default);
  let whole = list(lower, default()).expect("the style ends");
  assert_eq!(whole.expect("a list").titles.len(), 41);
  let heads = Limits { heads: 20_000, ..default() };
  assert_eq!(list("", heads.clone()).map(|list| list.is_some()), Ok(true));
  assert_eq!(list(lower, heads), Err(Limit::Size));
  let text = Limits { text: 20_000, ..default() };
  assert_eq!(list("", text), Err(Limit::Size));
}
