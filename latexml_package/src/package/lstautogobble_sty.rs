//! lstautogobble (lstaddons): the listings keys `autogobble` and `ungobble`, which `listings_sty/gobble.rs` reads. The raw
//! file only declares them and measures the first line inside listings' own reader.
use crate::prelude::*;

LoadDefinitions!({
  RequirePackage!("listings");
  DefKeyVal!("LST", "autogobble", "", "true");
  DefKeyVal!("LST", "ungobble", "");
});
