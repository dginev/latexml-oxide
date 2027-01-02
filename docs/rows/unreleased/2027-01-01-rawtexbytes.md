## Rows

v0.8.1:

  - NUMPRINTMATHSIGN — [binding] numprint's product sign in a formula is the character × without a role, an invisible times
    before it (`numprint_sty.rs:247`, `:248`, `:254`): `$\numprint{5e3}$` has `role="UNKNOWN">×`. A western 8-bit `inputenc` hid it
    until RAWTEXBYTES. Cure: `\ifmmode\times\else ×\fi` there, as the signs of `:242-244`. RED
    `package-bindings/numprint_product_sign_in_a_formula.tex`; none of 31 numprint papers changed; take with NUMPRINTCDOT; 1

v0.8.2:

  - LINEUTF8FALLBACK — [engine] one byte that is no UTF-8 makes `Mouth::decode_bytes` (`mouth.rs`) read its whole line as Latin-1:
    "Öztürk" beside it prints "ÃztÃ¼rk", where pdflatex keeps the valid letters. 2412.16573, one reference. 32 of 6,000 papers
    have such a line, 31 of them with names in a Chinese or Cyrillic encoding, where neither reading is right: look at the cure
    (valid pieces kept, `decode_byte_run`) on those; 1

## Notes

- COPYNAMEBYTES, a second shape: a paper's own class that reads `[koi8-r]{inputenc}` before `\LoadClass{svmult}`, with a KOI8-R
  svmult.cls beside it, prints its theorem name "ìÅÍÍÁ" (pdflatex, and ours before RAWTEXBYTES, "Лемма"). Synthetic. Cure:
  `raw_tex_quoting_file` (`shipped_class.rs`) in `sv_support_sty/theorems.rs:143` and the other class bindings that quote a copy.
- A `{filecontents}` pos.sty with an accent under kotex prints "Pr貥ntateur", 0.8.0 alike: the virtual file does not say whether
  its characters are bytes (KOI8-R needs the document's catcodes). Synthetic.
- `\catcode176=9 \usepackage{siunitx}`: 6 Errors from siunitx's own code, the printed text right; 0.8.0 none. Synthetic.
- A Rhai binding whose `RawTeX` makes a character above U+007F active in its own text and defines it there
  (``\catcode`é=13 \def é{…}``) gets an Error now, as our own text no longer reads active characters of that range. None in the tree.

## Closes

- RAWTEXBYTES — guards `unicode-catcodes/our_code_keeps_its_characters_*`, `package-bindings/ecrc_copyright_sign_after_koi8r`,
  `perfect_kernel_batchrawtexbytes`; OD 1649.
