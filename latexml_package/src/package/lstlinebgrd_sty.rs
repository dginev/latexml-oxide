//! lstlinebgrd (lstaddons): the listings keys `linebackground*`, whose colour `listings_sty/colours.rs` states on each line. The
//! raw file only declares them and paints the colour from listings' own `\lst@PlaceNumber`.
use crate::prelude::*;

LoadDefinitions!({
  RequirePackage!("listings");
  RequirePackage!("xcolor");
  DefKeyVal!("LST", "linebackgroundcolor", "");
  // The bar's box; a line's element is as wide and as high as its line.
  DefKeyVal!("LST", "linebackgroundsep", "");
  DefKeyVal!("LST", "linebackgroundwidth", "");
  DefKeyVal!("LST", "linebackgroundheight", "");
  DefKeyVal!("LST", "linebackgrounddepth", "");
  DefKeyVal!("LST", "linebackgroundcmd", "");
});
