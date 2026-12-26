use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!({
  // exscale.sty:51-56: the large symbols follow the size of the formula (the kernel's keep 10pt)
  RawTeX!(r"\ifcsname OMX/cmex/m/n\endcsname\DeclareFontShape{OMX}{cmex}{m}{n}{<-8>cmex7<8>cmex8<9>cmex9<10->cmex10}{}\fi");
});
