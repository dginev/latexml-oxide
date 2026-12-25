use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl L24: RequirePackage('aastex', withoptions => 1)
  require_package_with_options("aastex")?;
  // (emulateapj5.sty:203-214 sets a page of its own over the class's: astro-ph0209586)
  declare_page_unknown();
});
