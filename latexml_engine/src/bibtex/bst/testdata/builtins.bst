ENTRY { author title year } { n } { label }
INTEGERS { i }
STRINGS { s t }
MACRO {acm} {"ACM Press"}
FUNCTION {show} { "[" swap$ * "]" * write$ newline$ }
FUNCTION {num} { int.to.str$ show }
READ
FUNCTION {strings}
{ "a{\'E}bc de" #4 text.prefix$ show
  "{\'E}tude" "l" change.case$ show
  "The {\TeX}book: A {S}equel: {\'E}tude {\AA}" "t" change.case$ show
  "The {\TeX}book: {\ae}on" "u" change.case$ show
  "a{\'E}-b~c_d {\ss}{\OE} 1!" purify$ show
  "abcdef" #2 #3 substring$ show
  "abcdef" #-2 #3 substring$ show
  "abcdef" #0 #3 substring$ show
  "abc" #2 global.max$ substring$ show
  "end.}" add.period$ show
  "end}" add.period$ show
  "why?" add.period$ show
  "" add.period$ show
  "{\'E}a{bc} d" text.length$ num
  "Hello {\ae} W" width$ num
  "A and B  AND {C and D} and others" num.names$ num
  "b" chr.to.int$ num
  #98 int.to.chr$ show
  "" empty$ num "  " empty$ num year empty$ num crossref missing$ num
  "a" "b" * "ab" = num #3 #4 < num #3 #4 > num #3 #4 - num
  "x" duplicate$ * show "x" "y" swap$ * show
  quote$ show cite$ show type$ show
  #3 'i := { i #0 > } { i int.to.str$ write$ i #1 - 'i := } while$ newline$
  author empty$ { "none" } { "some" } if$ show
}
FUNCTION {names}
{ author num.names$ 'i :=
  { i #0 > }
    { author i "{ff~}{vv~}{ll}{, jj}" format.name$ show
      author i "{f.~}{vv~}{ll}{, jj}" format.name$ show
      author i "{vv{ } }{ll{ }}{  ff{ }}{  jj{ }}" format.name$ show
      author i "{v{}}{l{}}" format.name$ show
      author i "{f{x}}{ll}" format.name$ show
      i #1 - 'i :=
    }
  while$
}
ITERATE {names}
FUNCTION {presort} { author purify$ "l" change.case$ 'sort.key$ := }
ITERATE {presort}
SORT
FUNCTION {last} { cite$ write$ newline$ }
ITERATE {last}
FUNCTION {once} { i #0 = { #1 'i := strings } 'skip$ if$ }
ITERATE {once}
REVERSE {last}
