/// boundary-safe forward cursor over `&str` — the shared answer to the
/// byte-index scanners inherited from Perl's character-oriented string ops
pub mod char_cursor;
/// image file helpers — port of `LaTeXML::Util::Image`
pub mod image;
/// log recording and reporting interface
pub mod logger;
/// the Mathematics Subject Classification's editions, and the edition a list of codes is stamped with
pub mod msc;
/// helper methods for file system paths
pub mod pathname;
/// the box of a PDF's first page, by its page tree
mod pdf_page;
/// files trusted only when this user wrote them (format dump caches)
pub mod private_files;
/// "radix" may be a misnomer here. Primarily used to generate labels, or uniquifying suffixes to
/// make ID's
pub mod radix;
/// the log of tests skipped on this machine
pub mod test_skip;
/// helpers for extracting structured data from replacement (and other) strings
pub mod text;
pub mod thread;
