## Rows

v0.8.2:

  - LINEUTF8FALLBACK — [engine] one byte that is no UTF-8 makes `Mouth::decode_bytes` (`mouth.rs`) read its whole line as Latin-1:
    "Öztürk" beside it prints "ÃztÃ¼rk", where pdflatex keeps the valid letters. 2412.16573, one reference. 32 of 6,000 papers
    have such a line, 31 of them with names in a Chinese or Cyrillic encoding, where neither reading is right: look at the cure
    (valid pieces kept, `decode_byte_run`) on those; 1

## Notes

- COPYNAMEBYTES: the theorem names of a KOI8-R svmult.cls or llncs.cls read after the paper's own class has loaded `[koi8-r]{inputenc}`
  are right ("Лемма", `define_theorem_set` of `sv_support_sty/theorems.rs`). Other bindings quote a copy's words through `raw_tex`, so an
  8-bit word there prints its Latin-1 characters after an earlier `inputenc`; cure `raw_tex_quoting_file` (`shipped_class.rs`), no
  paper known: `lipics_cls.rs:375` (headings), `svmult_cls.rs:125` (`\@thmcounterend`),
  `sn_jnl_cls.rs:276` (`\theenumii`), `wileynjd_cls.rs:798` (theorem styles), `mn2e_cls.rs:86` (journal abbreviations), and, by reading, the callers of
  `shipped_class_label`. An ICML copy's notice inside its `\DeclareOption{accepted}{…}` is read by `declare_notice_option` as Latin-1 too
  (KOI8-R "Привет" shows "ðÒÉ×ÅÔ", 0.8.0 alike).
- A `numprint.cfg` that says `\npproductsign{\times}` prints the right sign, but as a formula inside the number (before: a character);
  no paper of the census ships one.
- `$\npproductsign{\times}\numprint{5e3}$`: numprint's setter in a formula prints its argument and sets nothing (Perl's
  numprint.sty.ltxml:87-92 alike); pdflatex sets it. Synthetic.
- A `{filecontents}` pos.sty with an accent under kotex prints "Pr貥ntateur", 0.8.0 alike: the virtual file does not say whether
  its characters are bytes (KOI8-R needs the document's catcodes). Synthetic.
- `\catcode176=9 \usepackage{siunitx}`: 6 Errors from siunitx's own code, the printed text right; 0.8.0 none. Synthetic.
- A Rhai binding whose `RawTeX` makes a character above U+007F active in its own text and defines it there
  (``\catcode`é=13 \def é{…}``) gets an Error now, as our own text no longer reads active characters of that range. None in the tree.

## Closes

- RAWTEXBYTES — guards `unicode-catcodes/our_code_keeps_its_characters_*`, `package-bindings/ecrc_copyright_sign_after_koi8r`,
  `perfect_kernel_batchrawtexbytes`; OD 1649, OD 1653.
- NUMPRINTCDOT — guard `package-bindings/numprint_default_product_sign`; the sign in a formula
  `package-bindings/numprint_product_sign_in_a_formula`.
