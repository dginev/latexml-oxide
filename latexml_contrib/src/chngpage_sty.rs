use latexml_package::prelude::*;

LoadDefinitions!({
  // memoir up to 3.9.1 marks chngpage loaded (memoir.cls:12218 `\EmulatedPackage{chngpage}`) without
  // defining its commands — memoir's own `\checkoddpage` stands in — so nothing is loaded under memoir
  // (3.9.2 requires changepage instead, whose names chngpage clashes with: pdflatex stops there); its
  // list `{adjustwidth}` is replaced below either way (changepage_sty.rs).
  if !class_loaded("memoir") {
    // chngpage is changepage's predecessor with its own macros, not an alias: `[strict]` (:21),
    // `\ifcpoddpage` (:32), the `cp@cnt` and `cp@tempcnt` counters (:33-34), `\cplabelprefix`
    // (:35), `\checkoddpage` (:48), `\cplabel{}` (:54).
    InputDefinitions!("chngpage", noltxml => true, extension => Some(Cow::Borrowed("sty")));
    RawTeX!(crate::changepage_sty::ONE_COLUMN_CH_NGETEXT);
  }
  // Its `{adjustwidth}[3][\@empty]` (:113) is a list, as changepage's (changepage_sty.rs): the
  // body in the flow, its paragraph closed before the end, the three arguments read, not typeset.
  DefEnvironment!("{adjustwidth} OptionalUndigested Undigested Undigested", "#body",
    mode => "internal_vertical",
    after_digest_begin => sub[whatsit] { crate::changepage_sty::adjustwidth_list(whatsit, 2)?; },
    before_digest_end => { leave_horizontal()?; });
});
