use super::{calls::*, *};
use crate::pre_bibtex::PreBibTeX;

/// biblatex.def's own declarations, as far as the tests need them.
const BIBLATEX: &str = r"
\DeclareDatamodelFields[type=list, datatype=name]{author,editor,shortauthor,sortname}
\DeclareDatamodelFields[type=field, datatype=date]{date,origdate}
\DeclareDatamodelFields[type=field, datatype=integer]{sortyear,volume}
\DeclareDatamodelFields[type=field, datatype=literal]{title,booktitle,label,shorthand,sorttitle}
\DeclareDatamodelFields[type=field, datatype=key]{sortkey,presort}
\DeclareDatafieldSet{setnames}{\member[datatype=name, fieldtype=list]}
\DeclareDriverSourcemap[datatype=bibtex]{\map{\step[typesource=phdthesis, typetarget=thesis, final]}
  \map{\step[fieldsource=key, fieldtarget=sortkey]}}
\DeclareLabelname{\field{shortauthor}\field{author}\field{editor}}
\DeclareLabeltitle{\field{title}}
\DeclareLabeldate{\field{date}\field{year}\literal{nodate}}
\DeclareExtradate{\scope{\field{labelyear}\field{year}}}
\DeclareExtradateContext{\field{labelname}\field{labeltitle}}
\DeclareLabelalphaTemplate{
  \labelelement{
    \field[final]{shorthand}
    \field{label}
    \field[strwidth=3,strside=left,ifnames=1]{labelname}
    \field[strwidth=1,strside=left]{labelname}}
  \labelelement{\field[strwidth=2,strside=right]{year}}}
\DeclareLabelalphaNameTemplate{
  \namepart[use=true, pre=true, strwidth=1, compound=true]{prefix}
  \namepart{family}}
\DeclareSortingNamekeyTemplate{
  \keypart{\namepart[use=true]{prefix}\namepart{family}}
  \keypart{\namepart{given}}\keypart{\namepart{suffix}}\keypart{\namepart[use=false]{prefix}}}
\DeclarePresort{mm}
\DeclareSortingTemplate{none}{\sort{\citeorder}\sort{\intciteorder}}
\DeclareSortingTemplate{nty}{
  \sort{\field{presort}}
  \sort[final]{\field{sortkey}}
  \sort{\field{sortname}\field{author}\field{editor}\field{sorttitle}\field{title}}
  \sort{\field{sorttitle}\field{title}}
  \sort{\field{sortyear}\field{year}}
  \sort{\field{volume}\literal{0}}}
\DeclareSortingTemplate{anyt}{
  \sort{\field{presort}}
  \sort{\field{labelalpha}}
  \sort[final]{\field{sortkey}}
  \sort{\field{sortname}\field{author}\field{editor}}
  \sort{\field{sortyear}\field{year}}
  \sort{\field{sorttitle}\field{title}}}
\DeclareDataInheritance{proceedings}{inproceedings}{\inherit{title}{booktitle}\noinherit{sorttitle}}
\DeclareDataInheritance{*}{*}{\noinherit{label}\noinherit{crossref}}
\ExecuteBibliographyOptions{labeldateparts=false}
";
const ALPHABETIC: &str = r"\ExecuteBibliographyOptions{labelalpha,maxalphanames=3,sorting=anyt}";
const AUTHORYEAR: &str =
  r"\ExecuteBibliographyOptions{labeldateparts,uniquename,uniquelist,maxcitenames=2,sorting=nty}";

/// The list for `declared` after biblatex's own: `key` or `key label`, the letters of a label and a year as `/1`.
fn list(declared: &str, bib: &str, cited: &str) -> String {
  let mut control = Control::default();
  for code in [BIBLATEX, declared] {
    for call in calls(&without_comments(code), is_declaration) {
      control.declare(&call);
    }
  }
  let mut bib = PreBibTeX::new_from_string(bib);
  bib.parse_top_level().expect("a .bib");
  let request = Request {
    control,
    cited: items(cited).map(str::to_string).collect(),
    others: Label {
      printed: "+".to_string(),
      sorted:  "+".to_string(),
    },
  };
  let listed = request.list(&bib.entries).into_iter().map(|entry| {
    let field = |name: &str| {
      entry
        .fields
        .iter()
        .find(|(own, _)| own == name)
        .map(|(_, value)| value.as_str())
    };
    let label = field("labelalpha")
      .map(|label| format!(" {label}"))
      .unwrap_or_default();
    let letter = field("extraalpha")
      .or(field("extradate"))
      .map(|n| format!("/{n}"))
      .unwrap_or_default();
    format!("{}{label}{letter}", bib.entries[entry.place].key)
  });
  listed.collect::<Vec<_>>().join("; ")
}

#[test]
fn calls_are_read_with_their_arguments() {
  let read = calls(
    "\\def\\x{\\sort{no}}% \\sort{no}\n\\sort * [a={]},b] {x{y}\\}} {z}\\sort",
    |name| name == "sort",
  );
  let read: Vec<_> = read
    .iter()
    .map(|call| (call.options.as_deref(), call.groups.join("|")))
    .collect();
  // (the comment is not taken off here)
  assert_eq!(read, [
    (None, "no".to_string()),
    (Some("a={]},b"), "x{y}\\}|z".to_string()),
    (None, String::new())
  ]);
  assert_eq!(without_comments("a\\% b% c\n%d\ne"), "a\\% be");
  let options: Vec<_> = settings("a = {b,c} , d,, e=").collect();
  assert_eq!(options, [("a", "b,c"), ("d", "true"), ("e", "")]);
}

#[test]
fn a_document_declares_its_label() {
  let declared = r"\ExecuteBibliographyOptions{labelalpha,sorting=anyt}
    \DeclareLabelalphaTemplate{
      \labelelement{\field[strwidth=2,strside=left]{labelname}}
      \labelelement{\literal{:}}
      \labelelement{\field[strwidth=4,strside=left]{year}}}";
  let bib = "@book{a, author={Zed, Z. and Bell, B.}, title={T}, year=2020} @book{b, author={Cole, C.}, title={U}, year=1990}";
  assert_eq!(list(declared, bib, "a,b"), "b Co:1990; a ZeBe:2020");
}

#[test]
fn an_accent_counts_after_the_letters() {
  let bib =
    "@book{a, author={Jeon, H. and Aupetit, Michaël and Shin, D.}, title={Measuring}, year=2025}
    @book{b, author={Jeon, H. and Aupetit, Michael and Shin, D.}, title={Sanity}, year=2022}";
  assert_eq!(list("", bib, "a,b"), "b; a");
}

#[test]
fn labels_spell_the_names_and_the_year() {
  let bib = r#"@book{zed, author={Zed, Z.}, title={T}, date={2001-03/2002}}
    @book{two, author={Baker, B. and Reed, R.}, title={Second}, year=2022}
    @book{one, author={Baker, B. and Rand, R.}, title={First}, year=2022}
    @book{fou, author={Ames, A. and Bond, B. and Cole, C. and Dent, D.}, title={Four}, year=2021}
    @book{oth, author={Adams, A. and others}, title={Others}, year=2003}
    @book{ega, author={Young, Y.}, title={Known}, year=1960, shorthand={EGA}}
    @book{lab, author={Young, Y.}, title={Labelled}, year=1961, label={X_1}}
    @book{non, title={Nobody}, year=1950}
    @book{lit, author={D'Arc-{\'E}tat, J.}, title={No date}, year={in press}}
    @book{off, author={Zed, Z.}, title={No label}, year=2001, options={skiplab}}"#;
  assert_eq!(
    list(ALPHABETIC, bib, "zed,two,one,fou,oth,ega,lab,non,lit,off"),
    "off; non 50; oth Ada+03; fou Ame+21; one BR22/1; two BR22/2; lit DArss; ega EGA; lab X_161; zed Zed01"
  );
}

#[test]
fn names_are_divided_as_biber_divides_them() {
  let read = |name: &str| {
    let entry = Entry::read("k", "book", &[("author".to_string(), name.to_string())], &{
      let mut control = Control::default();
      calls(BIBLATEX, is_declaration)
        .iter()
        .for_each(|call| control.declare(call));
      control
    });
    let names = entry.fields["author"].names().expect("names");
    let names: Vec<String> = names.list.iter().map(|name| name.parts.join("|")).collect();
    names.join(" & ")
  };
  for (name, parts) in [
    ("Jan van den Berg", "van den|Berg|Jan|"),
    ("van den Berg, Jan", "van den|Berg|Jan|"),
    ("Beira da Veiga, L.", "|Beira da Veiga|L.|"),
    ("King, Jr., Martin", "|King|Martin|Jr."),
    ("A.~Laurain", "|A.~Laurain||"),
    ("R. Agrawal, ", "|Agrawal|R.|"),
    (
      "{Open Group} AND B{\\'e}la {\\v C}ech",
      "|{Open Group}|| & |C\u{30c}ech|Be\u{301}la|",
    ),
    ("family=Berg, given=Jan, prefix=van", "van|Berg|Jan|"),
    (
      "{\\'e}. {\\relax de} Broglie",
      "e\u{301}.|{\\relax de} Broglie||",
    ),
    ("Jan {v}an Berg", "|Berg|Jan {v}an|"),
    ("Gerard 't Hooft", "|Hooft|Gerard 't|"),
    ("Jan {\\'e}re {\\ss}en", "e\u{301}re|{ß}en|Jan|"),
    ("Jan \\o re Berg", "øre|Berg|Jan|"),
  ] {
    let (name, parts) = (name, parts.to_string());
    assert_eq!(read(name), parts, "{name}");
  }
}

#[test]
fn a_prefix_counts_where_the_options_use_it() {
  let bib = "@book{b, author={van den Berg, J.}, title={T}, year=2001}
    @book{w, author={de la Cruz, A. and Wu, B.}, title={T}, year=2004}
    @book{c, author={Cole, C.}, title={T}, year=2002}
    @book{k, author={family=Abt, given=K., prefix=von, useprefix=true}, title={T}, year=2003}";
  assert_eq!(
    list(ALPHABETIC, bib, "b,w,c,k"),
    "b Ber01; c Col02; w CW04; k vAbt03"
  );
  let used = format!(r"{ALPHABETIC}\ExecuteBibliographyOptions{{useprefix=true}}");
  assert_eq!(
    list(&used, bib, "b,w,c,k"),
    "c Col02; w dlCW04; k vAbt03; b vdBer01"
  );
}

#[test]
fn fields_and_declarations_steer_the_order() {
  let bib = r"@book{z, author={Abel, A.}, title={T}, year=2000, presort={zz}}
    @book{k, author={Zed, Z.}, title={T}, year=2000, key={Aa}}
    @book{s, author={Zed, Z.}, title={T}, year=2000, sortname={Ab, A.}}
    @book{t, title={The Ant}, sorttitle={Ant}, year=2000}
    @book{e, author={Abel, A.}, title={T}, year=2000, volume={XIV}}
    @book{d, author={Abel, A.}, title={T}, year=2000, volume={9}}
    @misc{x, author={Aaa, A.}, title={T}, year=2000}";
  assert_eq!(list("", bib, "z,k,s,t,e,d,x"), "k; x; s; d; e; t; z");
  let declared = r"\DeclareSortExclusion{misc}{author}
    \DeclareNosort{\nosort{title}{\regexp{\A T}}}
    \DeclareSortingTemplate{mine}{
      \sort[direction=descending]{\field[strwidth=2]{year}}
      \sort{\field{author}\field{title}}}
    \ExecuteBibliographyOptions{sorting = mine}";
  let bib = "@book{a, author={Bell, A.}, title={T}, year=1990} @book{b, author={Bell, B.}, title={T}, year=2001}
    @book{c, author={Abel, B.}, title={T}, year=2009} @misc{d, author={Abel, B.}, title={T Zz}, year=2009}";
  assert_eq!(list(declared, bib, "a,b,c,d"), "c; b; d; a");
}

#[test]
fn a_cut_list_of_names_sorts_after_the_whole_ones() {
  let bib = "@book{a, author={Bell, B. and Abel, A. and Cole, C.}, title={T}, year=2000}
    @book{b, author={Bell, B. and Zed, Z.}, title={T}, year=2005}
    @book{c, author={Bell, B.}, title={T}, year=2009}
    @book{d, author={Bell, B. and Cole, C. and Abel, A.}, title={T}, year=1999}";
  let cut = r"\ExecuteBibliographyOptions{maxnames=2}";
  assert_eq!(list(cut, bib, "a,b,c,d"), "c; b; d; a");
  assert_eq!(list("", bib, "a,b,c,d"), "c; a; d; b");
}

#[test]
fn a_letter_tells_works_of_one_name_and_year_apart() {
  let bib = "@book{a, author={Bell, Bob}, title={Z}, year=2020} @book{b, author={Bell, Bob}, title={Y}, year=2020}
    @book{c, author={Bell, Ann}, title={T}, year=2020} @book{d, title={Alone}, year=2020}
    @book{e, author={Cole, C. and Abel, A. and Dent, D.}, title={T}, year=2020}
    @book{f, author={Cole, C. and Bond, A. and Dent, D.}, title={T}, year=2020}
    @book{g, author={Bell, Bob}, title={X}, date={2020/2021}} @book{h, title={Alone}, year=2020}";
  let all = "a,b,c,d,e,f,g,h";
  assert_eq!(list(AUTHORYEAR, bib, all), "d/1; h/2; c; g; b/1; a/2; e; f");
  let plain =
    format!(r"{AUTHORYEAR}\ExecuteBibliographyOptions{{uniquename=false,uniquelist=false}}");
  assert_eq!(
    list(&plain, bib, all),
    "d/1; h/2; c/1; g; b/2; a/3; e/1; f/2"
  );
}

#[test]
fn the_list_holds_what_biber_lists() {
  let none = r"\ExecuteBibliographyOptions{sorting=none}";
  let bib = r"@inproceedings{a, author={A}, title={T}, crossref={p}, year=1}
    @inproceedings{b, author={B}, title={T}, crossref={q}, year=1} @inproceedings{c, author={C}, title={T}, crossref={q}}
    @proceedings{p, title={P}, sorttitle={S}, label={L}, year=2} @proceedings{q, title={Q}, year=2}
    @book{n, author={N}, title={T}, note={see \cite{m}}, ids={old, older}} @book{m, title={M}} @book{u, title={U}}";
  assert_eq!(list(none, bib, "b,older,c,a,nowhere"), "b; n; c; a; m; q");
  assert_eq!(list(none, bib, "c,*,a"), "c; a; b; p; q; n; m; u");
  let mut parsed = PreBibTeX::new_from_string(bib);
  parsed.parse_top_level().expect("a .bib");
  let mut control = Control::default();
  calls(BIBLATEX, is_declaration)
    .iter()
    .for_each(|call| control.declare(call));
  let request = Request {
    control,
    cited: vec!["a".to_string()],
    others: Default::default(),
  };
  let fields = [("labelname", "{A}"), ("booktitle", "P")];
  let fields = fields.map(|(name, value)| (name.to_string(), value.to_string()));
  assert_eq!(request.list(&parsed.entries), [Listed {
    place:  0,
    fields: fields.to_vec(),
  }]);
}

#[test]
fn characters_are_ordered_as_unicode_orders_them() {
  let case = collate::Case {
    compared:    true,
    upper_first: true,
  };
  let mut texts = [
    "b",
    "B",
    "ab",
    "a b",
    "a-b",
    "é",
    "e",
    "f",
    "1",
    "Æon",
    "aeon",
    "\u{10FFFD}",
    "Łe",
    "la",
    "一",
  ];
  texts.sort_by_key(|text| collate::key(text, case));
  assert_eq!(texts, [
    "1",
    "a b",
    "a-b",
    "ab",
    "aeon",
    "Æon",
    "B",
    "b",
    "e",
    "é",
    "f",
    "la",
    "Łe",
    "一",
    "\u{10FFFD}"
  ]);
}

#[test]
fn a_field_is_padded_to_any_width() {
  let declared = r"\ExecuteBibliographyOptions{sorting=wide}
    \DeclareSortingTemplate{wide}{\sort{\field[padwidth=9999999999999999999]{volume}}}";
  let bib = "@book{a, volume={12}}@book{b, volume={3}}";
  assert_eq!(list(declared, bib, "a,b"), "b; a");
}

/// A part of a name is padded to the longest of the list, which has no space after it: with a longer prefix in the list
/// `van Nunen` comes first.
#[test]
fn a_name_part_is_as_wide_as_the_longest() {
  let bib = "@book{w, author={{Van De Wiel}, M.}}@book{n, author={van Nunen, E.}}@book{d, author={van der Zee, D.}}";
  let declared = r"\ExecuteBibliographyOptions{sorting=nty,useprefix}";
  assert_eq!(list(declared, bib, "w,n"), "w; n");
  assert_eq!(list(declared, bib, "w,n,d"), "n; w; d");
}

#[test]
fn a_long_name_makes_no_other_longer() {
  let long = "Foo ".repeat(10_000);
  let bib = format!("@book{{x, author={{Zed, {long}}}}}@book{{a, author={{Abel, A}}}}");
  let mut control = Control::default();
  let calls = calls(BIBLATEX, is_declaration);
  calls.iter().for_each(|call| control.declare(call));
  let fields = |author: &str| [("author".to_string(), author.to_string())];
  let read = |author: &str| Entry::read("k", "book", &fields(author), &control);
  let entries = [read(&format!("Zed, {long}")), read("Abel, A")];
  assert_eq!(sort::widths(&entries), [0, 4, 128, 0]);
  assert_eq!(list("", &bib, "x,a"), "a; x");
}

/// The runs of a sort key compare as the texts they stand for.
#[test]
fn runs_of_a_weight_compare_as_written_out() {
  let case = collate::Case {
    compared:    true,
    upper_first: true,
  };
  let texts = [
    "", "a", "a ", "a  ", "a   b", "a  bb", "a  b", "a b", "aa", "aab", "ab", "abb", "b",
  ];
  for a in texts {
    for b in texts {
      assert_eq!(
        collate::key(a, case).cmp(&collate::key(b, case)),
        a.cmp(b),
        "{a:?} {b:?}"
      );
    }
  }
}
