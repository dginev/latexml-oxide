use std::{
  cell::{RefCell, RefMut},
  collections::{VecDeque, hash_map::Entry},
  sync::LazyLock,
};

use rustc_hash::{FxHashMap, FxHashSet as HashSet};

// use std::mem;
// use std::rc::Rc;
use crate::alignment::Alignment;
use crate::{
  DigestedData,
  common::{
    arena::{self, SymStr},
    dimension::Dimension,
    error::*,
    float::Float,
    glue::{FillCode, Glue},
    locator::Locator,
    mudimension::MuDimension,
    muglue::MuGlue,
    number::Number,
    numeric_ops::{MAX_DIMEN, MAX_INTEGER, NumericOps, UNITY, fixpoint, fixpoint_unit_checked},
    object::Object,
    store::Stored,
  },
  definition::{
    Definition,
    conditional::ConditionalType,
    register::{Register, RegisterType, RegisterValue},
  },
  mouth::Mouth,
  state::*,
  token::{Catcode, TOKEN_ENDCSNAME, TOKEN_RELAX, Token},
  tokens::Tokens,
};

/// The digit classes of tex.web §444-445 (Perl `readDigits`' `[0-9]`,
/// `[0-7]`, `[0-9A-F]` ranges). Plain predicates, not regexes: every digit of
/// every number scan passes through `read_digits`, and a regex match there
/// was ~11% of a pgfmath-heavy run (pgf-interference-en, 2026-09-23 profile).
fn is_decimal_digit(c: char) -> bool { c.is_ascii_digit() }
fn is_octal_digit(c: char) -> bool { ('0'..='7').contains(&c) }
fn is_hex_digit(c: char) -> bool { c.is_ascii_digit() || ('A'..='F').contains(&c) }

/// Cached snapshot of `LXML_TRACE_GROUP_END` env var, sampled exactly
/// once per process. Inlining `std::env::var(...)` on the hot
/// `read_x_token` path was triggering SIGSEGVs in `__GI_getenv` under
/// concurrent test-thread execution: glibc's `getenv` walks the
/// process-global `environ` array unprotected, and the volume of
/// concurrent calls (millions/sec across N threads) made the unsafe
/// concurrent walks visible. The fix is to read the env var ONCE at
/// static-init time; subsequent checks are a free atomic load.
pub static TRACE_GROUP_END: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LXML_TRACE_GROUP_END").is_ok());

/// Cached `LATEXML_CSNAME_TRACE` flag + the shared lookahead dump used by
/// both csname-assembly error sites: reads up to 40 tokens, prints them,
/// and puts them back (a counted-read/retracting-unread round trip — align
/// ledger symmetric).
pub static CSNAME_TRACE: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_CSNAME_TRACE").is_ok());

fn csname_trace_lookahead(tag: &str, cs: &str, bad: &Token) -> Result<()> {
  let mut ahead = Vec::new();
  for _ in 0..40 {
    match read_token()? {
      Some(t) => ahead.push(t),
      None => break,
    }
  }
  eprintln!(
    "CSNAME-TRACE({tag}) partial={cs:?} bad={bad} ahead={}",
    Tokens::new(ahead.clone())
  );
  unread_vec(ahead);
  Ok(())
}

// `\noexpand`'d tokens are represented per-token by the `\special_relax` family
// (`Token::is_noexpand_family` / `token::noexpand_family`): the shadowed token's
// identity is encoded in the CS name, so it survives storage and dumps without a
// global smuggle slot. The family resolves to `\relax` meaning via the
// `state::lookup_meaning` fallback. Faithful to TeX's `no_expand_flag`, which
// preserves the shadowed `cur_cs` while giving it relax meaning for one access.
use std::cell::Cell;

use crate::pin;

/// True when `token` is a `\noexpand`'d form (`\special_relax` family) shadowing
/// `target` — used by delimited-parameter / keyword matching so that, faithful to
/// TeX, a `\noexpand`'d token still matches its underlying identity.
fn special_relax_matches(token: &Token, target: &Token) -> bool {
  token.noexpand_shadowed().as_ref() == Some(target)
}
fn deferred_commands() -> HashSet<SymStr> {
  set!(
    pin!("\\the"),
    pin!("\\showthe"),
    pin!("\\unexpanded"),
    pin!("\\detokenize")
  )
}
thread_static! {
  static DEFERRED_COMMANDS: HashSet<SymStr> = deferred_commands();
}

// If it is a column ending token, Returns the token, a keyword and whether it is "hidden"
fn column_ends() -> [(Token, &'static str, bool); 6] {
  [
    // besides T_ALIGN
    (T_CS!("\\cr"), "cr", false),
    (T_CS!("\\crcr"), "crcr", false),
    (T_CS!("\\lx@hidden@cr"), "cr", true),
    (T_CS!("\\lx@hidden@crcr"), "crcr", true),
    (T_CS!("\\lx@hidden@align"), "insert", true),
    (T_CS!("\\span"), "span", false),
  ]
}
thread_static! {
  static COLUMN_ENDS: [(Token, &'static str, bool); 6] = column_ends();
}

/// What a balanced read ([`read_balanced`]) does when it exhausts a mouth before
/// the braces balance.
///
/// Perl has no such distinction: `Gullet.pm` L465-472 reads `$$self{mouth}
/// ->readToken()` — the *current* mouth only — and `last`s at the boundary, so
/// every Perl mouth is [`Opaque`](BalancedBoundary::Opaque). Rust crosses the
/// boundary for token-level injections, which is a deliberate surpass-Perl
/// divergence (xint, see [`read_balanced`]) and must stay narrow: crossing from a
/// mouth that is *its own input* lets one runaway argument swallow everything
/// after it.
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum BalancedBoundary {
  /// The mouth is a token-level continuation of the enclosing stream
  /// (`\scantokens`, RawTeX): its `}` may legitimately live in the parent, so a
  /// balanced read drains it and resumes there.
  Transparent,
  /// The mouth is a self-contained input. A balanced read stops at its end, as
  /// Perl always does — an unbalanced argument loses the rest of *this* mouth
  /// and nothing more. An Opaque mouth that is also a file level (catchfile's
  /// opener) gets TeX's file-end recovery, like any file
  /// ([`recover_at_file_end`]).
  Opaque,
}

/// What the scanner is reading, for the recovery TeX makes when a file ends in
/// the middle of it: tex.web §305 `scanner_status` (with `warning_index`, the
/// command it names). A scan that owns a status sets it for its duration with
/// [`set_scanner_status`] and restores the enclosing one after, as tex.web
/// saves and restores it (§389 `macro_call`, §473 `scan_toks`); every nested
/// read that sets none inherits it. [`recover_at_file_end`] consults it.
///
/// tex.web's `skipping` (conditional text) is not modelled: a skip that runs
/// off an input level stops there, as Perl's does (`read_next_conditional`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScannerStatus {
  /// Not inside any of the scans below: a file's end is not a runaway.
  #[default]
  Normal,
  /// `defining`: a definition body, `\def`/`\edef` (§473 `scan_toks(true, _)`).
  Defining,
  /// `matching`: a macro's arguments (§389-391 `macro_call`).
  Matching,
  /// `aligning`: an alignment preamble (§777 `init_align`).
  Aligning,
  /// `absorbing`: a balanced text, `\message`, `\write`, `\toks=`,
  /// `\detokenize` … (§473 `scan_toks(false, _)`, eTeX `scan_general_text`).
  Absorbing,
}

impl ScannerStatus {
  /// The word tex.web §339 prints after "while scanning".
  fn scanning_what(self) -> &'static str {
    match self {
      ScannerStatus::Normal => "input",
      ScannerStatus::Defining => "definition",
      ScannerStatus::Matching => "use",
      ScannerStatus::Aligning => "preamble",
      ScannerStatus::Absorbing => "text",
    }
  }
}

/// Why a macro call's arguments are abandoned ([`argument_runaway`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Runaway {
  /// An argument ran off the end of a file (tex.web §338-339; §392 with `long_state=outer_call`): the tokens it had
  /// read, for [`abandon_runaway_call`].
  FileEnd(Vec<Token>),
  /// A non-`\long` macro met `\par` in its argument (§392, §399 with `long_state=call`): the `\par` as read;
  /// `inserted` when it is the one §395 inserts at an extra `}` ([`insert_par_at_extra_brace`]), not the input's.
  Paragraph { par: Token, inserted: bool },
  /// A macro re-requested at the true end of all input an argument it missed there ([`note_missing_argument`]): the
  /// put-back stays in the input; `first` the first such call of that macro and argument, the one reported.
  TrueEnd { first: bool },
}

/// Restores the enclosing [`ScannerStatus`] (and `warning_index`) when it
/// drops, on every exit path of the scan that set it, `?` included.
/// The runaway argument ([`argument_runaway`]) is scoped the same way: a scan
/// starts without one, and the enclosing scan's comes back when it ends.
#[must_use = "the scanner status is restored when this guard drops"]
pub struct ScannerStatusGuard {
  status:            ScannerStatus,
  warning_index:     Option<Token>,
  runaway_argument:  Option<Runaway>,
  par_ends_argument: bool,
  ended:             bool,
}

impl ScannerStatusGuard {
  /// End the scan now and hand back the macro argument that ran off a file
  /// inside it, if one did ([`argument_runaway`]): the tokens it had read,
  /// for [`abandon_runaway_call`]. A `macro_call` abandons itself then
  /// (tex.web §392; `Expandable::read_call_arguments`).
  pub fn end_taking_runaway_argument(mut self) -> Option<Runaway> {
    let mut gullet = gullet_root().borrow_mut();
    gullet.scanner_status = self.status;
    gullet.warning_index = self.warning_index.take();
    PAR_ENDS_ARGUMENT.with(|c| c.set(self.par_ends_argument));
    self.ended = true;
    std::mem::replace(&mut gullet.runaway_argument, self.runaway_argument.take())
  }
}

impl Drop for ScannerStatusGuard {
  fn drop(&mut self) {
    if self.ended {
      return;
    }
    // `try_`: a guard dropped while unwinding from a panic that holds the
    // gullet must not panic again; `initialize_gullet` resets the status.
    if let Ok(mut gullet) = gullet_root().try_borrow_mut() {
      gullet.scanner_status = self.status;
      gullet.warning_index = self.warning_index.take();
      gullet.runaway_argument = self.runaway_argument.take();
    }
    PAR_ENDS_ARGUMENT.with(|c| c.set(self.par_ends_argument));
  }
}

/// What [`recover_at_file_end`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileEndRecovery {
  /// Not a runaway: the scan is at [`ScannerStatus::Normal`], or the input
  /// level that ended is not a file with an enclosing input. The caller keeps
  /// its own end-of-input behaviour.
  NotARunaway,
  /// The file is closed and TeX's recovery tokens are the next input: a `}`
  /// for a definition or a text, `\cr}` for a preamble. Read on.
  Inserted,
  /// A macro argument ran off: the call is abandoned, so the reader stops and
  /// returns what it has, which the call discards.
  Abandoned,
}

#[derive(PartialEq, Debug)]
pub struct MouthRuntime {
  pub autoclose:       bool,
  pub mouth:           Mouth,
  /// eTeX `\everyeof`: when this mouth (an `\input` file or a `\scantokens`
  /// pseudo-file) is exhausted, the CURRENT `\everyeof` register tokens are inserted as
  /// TOKENS (not retokenized text — l3tl's rescan quarks and xint's
  /// captures depend on their token identity). Read at CLOSE time, per
  /// eTeX's file-end evaluation.
  pub insert_everyeof: bool,
  /// eTeX's `eof_seen[index]` (tex.web §362 as changed by etex.ch): the
  /// `\everyeof` payload is inserted ONCE, at this mouth's own level, the
  /// first time it runs dry — the mouth stays current until the payload is
  /// read, so a delimited scan inside the pseudo-file sees the payload as
  /// the file's last tokens and never crosses into the parent stream.
  /// `\endinput` sets it too (eTeX's `force_eof` ends the file without the
  /// payload, §362).
  pub eof_seen:        bool,
  /// The file's end runs `\InputIfFileExists`' code after `\@@input` ([`mark_file_hooks_mouth`]).
  pub file_hooks:      Option<FileHooksEnd>,
  /// See [`BalancedBoundary`]. Only consulted when `autoclose` is set and the
  /// mouth is not a file.
  pub boundary:        BalancedBoundary,
  /// Pushback LIFO stack: the "next to read" token is at `pushback.last()`.
  /// Invariant: reading pops from the back; `unread_one` pushes to the back;
  /// `unread_vec` iterates its input in reverse and pushes each — so the
  /// first element of an unread Vec ends up on top (= next to read).
  /// See `flush_mouth` for the rare FIFO-prepend semantics (\endinput).
  ///
  /// Previously a `VecDeque<Token>` — switched to a plain Vec because the
  /// hot-path is pure LIFO and VecDeque's push_front/pop_front machinery
  /// (head-pointer + wrap arithmetic) showed up at ~3.3% of total Ir in
  /// callgrind on siunitx-heavy fixtures.
  pub pushback:        Vec<Token>,
  /// How short the pushback has been since each input mark taken on this mouth ([`input_mark`]): every shortening of
  /// it tells the watch ([`PushbackWatch::note_len`]).
  watch:               PushbackWatch,
}

/// A content file read with latex.ltx's file hooks (`content::input_content_with_file_hooks`): its request, and
/// whether its load pushed ltfilehook's file-name stack, which its end pops (`content::input_file_ended`).
#[derive(PartialEq, Debug, Clone)]
pub struct FileHooksEnd {
  pub request: String,
  pub pop:     bool,
}

/// The input marks' watch on one mouth's pushback ([`input_mark`], [`input_unread_since`]): for each mark taken on the
/// mouth, the shortest the pushback has been since — no token below a mark's length was read while that is no less
/// than the length. Kept as runs: the marks from a run's serial up to the next run's share its shortest length, the
/// serials increasing and the lengths never decreasing towards the top, so a mark costs at most one run and a
/// shortening of the pushback one comparison, with the top run's length ([`floor`](Self::floor)); no token is copied.
/// A run whose every mark is read — the pushback more than [`MARK_HELD`] shorter than its shortest mark — is dropped:
/// its marks answer from the run below, no longer, or from none (read), and the reads below it are fast again.
#[derive(PartialEq, Debug, Default)]
struct PushbackWatch {
  runs:  Vec<WatchRun>,
  /// the top run's length, 0 when there is none: only a pushback shorter than it changes a run, so the fast read
  /// (`read_internal_token_checked`) pops only above it and every other shortening tells [`note_len`](Self::note_len)
  floor: usize,
}

/// A run of input marks on a [`PushbackWatch`].
#[derive(PartialEq, Debug, Clone, Copy)]
struct WatchRun {
  /// the serial of its first mark
  serial: u64,
  /// the shortest the pushback has been since that mark
  low:    usize,
  /// the shortest of its marks' lengths: the run is live while the pushback has been at most [`MARK_HELD`] shorter
  least:  usize,
}

impl WatchRun {
  fn live(&self) -> bool { self.low + MARK_HELD >= self.least }
}

impl PushbackWatch {
  /// The pushback is `len` tokens long now, shorter than it was.
  #[inline(always)]
  fn note_len(&mut self, len: usize) {
    if len < self.floor {
      self.lower(len);
    }
  }

  /// [`note_len`](Self::note_len) below the floor: the runs longer than `len` become one at `len` (joined to the run
  /// below when that is at `len` already), dropped when every mark of it is read.
  #[cold]
  #[inline(never)]
  fn lower(&mut self, len: usize) {
    let keep = self.runs.partition_point(|run| run.low <= len);
    let mut lowered = self.runs.drain(keep..).reduce(|first, run| WatchRun {
      least: first.least.min(run.least),
      ..first
    });
    if let Some(run) = lowered.as_mut() {
      run.low = len;
    }
    if let Some(run) = lowered.filter(WatchRun::live) {
      match self.runs.last_mut() {
        Some(below) if below.low == len => below.least = below.least.min(run.least),
        _ => self.runs.push(run),
      }
    }
    self.floor = self.runs.last().map_or(0, |run| run.low);
  }

  /// A mark `serial` taken with the pushback `len` tokens long: it joins the top run when that run is at `len` (the
  /// top run is never longer than the pushback).
  fn mark(&mut self, serial: u64, len: usize) {
    match self.runs.last_mut() {
      Some(top) if top.low == len => top.least = len,
      _ => self.runs.push(WatchRun { serial, low: len, least: len }),
    }
    self.floor = len;
  }

  /// No longer than the shortest the pushback has been since the mark `serial` — that, while the mark's run is live —,
  /// if a run of this mouth's holds a mark at or before it.
  fn shortest_since(&self, serial: u64) -> Option<usize> {
    let after = self.runs.partition_point(|run| run.serial <= serial);
    after.checked_sub(1).map(|run| self.runs[run].low)
  }
}

#[derive(Debug, Default)]
pub struct Gullet {
  pub runtime:              Option<MouthRuntime>,
  pub mouthstack:           VecDeque<MouthRuntime>,
  pub pending_comments:     VecDeque<Token>,
  pub token_limit:          Option<u64>,
  /// `--token-limit` or latexml.sty's `tokenlimit` set [`token_limit`](Self::token_limit): the source size no longer
  /// raises it ([`fix_token_limit`]).
  pub token_limit_fixed:    bool,
  /// Bytes of every source file opened so far this conversion — the basis
  /// of [`scale_token_limit_to_source`].
  pub source_bytes_total:   u64,
  pub pushback_limit:       Option<usize>,
  pub progress:             u64,
  /// The value of [`progress`](Self::progress) at which [`read_internal_token_checked`] next has more to do than
  /// take a token off the pushback: the token limit, the deadline's period, the cycle guard's window. 0 asks for it
  /// to be worked out on the next read ([`Gullet::next_full_read`]), and a write to any of those fields sets it so.
  full_read_at:             u64,
  /// The value of [`progress`](Self::progress) past which a read fails, a budgeted run's ([`read_budget`]).
  read_budget_at:           Option<u64>,
  /// A read failed for [`read_budget_at`](Self::read_budget_at).
  read_budget_spent:        bool,
  /// Token-progress floor above which [`cycle_guard`](Self::cycle_guard)
  /// engages. Defaults to `CYCLE_GUARD_ACTIVATE` (20M). Graphics packages
  /// whose healthy expansion legitimately runs to 100M+ tokens (pgf/tikz/xy)
  /// raise it via [`raise_cycle_guard_activate`] so their streams stay out of
  /// the per-token fingerprint regime; the 20G `token_limit` remains the hard
  /// backstop. `#[derive(Default)]` would zero this (guard-always-on), so it is
  /// set explicitly in the constructor and the per-conversion reset.
  pub cycle_guard_activate: u64,
  /// Windowed cycle detector over the expansion (read-token) stream — catches
  /// small-period infinite expansion loops (`\def\x{a\x}` etc.) far earlier
  /// and more cheaply than `token_limit`/`pushback_limit`. Gated on a high
  /// `progress` so normal documents never touch it. See [`crate::cycle_guard`].
  pub cycle_guard:          crate::cycle_guard::CycleGuard,
  /// Reading-context serial, mixed into every cycle-guard fingerprint so that
  /// windows never match ACROSS `reading_from_mouth` contexts: a cycle is only
  /// a cycle within one expansion context. Each `reading_from_mouth` entry
  /// allocates a fresh serial (from `ctx_next`) and restores the outer one on
  /// exit (`ctx_stack`), so (a) consecutive IDENTICAL short expansions — the
  /// math0402448 xymatrix per-cell `get_xmarg_id` stream — get distinct
  /// serials and can never concatenate into a pseudo-periodic window (the
  /// false positive an earlier blanket `reset()` suppressed), while (b) an
  /// OUTER loop's tokens keep their serial across inner expansions, so a
  /// runaway whose body calls `do_expand` each iteration (~164 call sites)
  /// remains detectable — the blind spot the blanket reset had (PR #249
  /// review P2-7).
  pub ctx_serial:           u64,
  ctx_next:                 u64,
  ctx_stack:                Vec<u64>,
  /// The last input mark's serial ([`input_mark`]), never reset: a mark is told from those of another mouth.
  mark_serial:              u64,
  /// tex.web `scanner_status` (see [`ScannerStatus`]).
  scanner_status:           ScannerStatus,
  /// tex.web `warning_index`: the command a runaway report names.
  warning_index:            Option<Token>,
  /// The tokens of a macro argument that ran off the end of a file, as read
  /// (see [`argument_runaway`]).
  runaway_argument:         Option<Runaway>,
  /// Each required argument missed at the true end of all input, by its caller and spec: the input left at its
  /// last miss, and whether a call was abandoned for it ([`note_missing_argument`]).
  true_end_misses:          FxHashMap<(Option<Token>, String), (usize, bool)>,
}

thread_local! {
  /// Debug-only (LATEXML_DEBUG_FATAL): ring of the most recent read tokens,
  /// dumped when the gullet cycle guard trips so the repeating window is
  /// identifiable from logs (this is how the math0402448 xymatrix
  /// false-positive was diagnosed).
  static DEBUG_RECENT_TOKENS: RefCell<VecDeque<String>> =
    RefCell::new(VecDeque::with_capacity(512));
  /// Depth of number/dimension/glue scans in progress (`read_number` & co.).
  /// tex.web §440ff `scan_int`'s digit/unit/keyword lookahead is pure
  /// expansion: an alignment tab or row end met there is an UNEXPANDABLE
  /// token that ends the scan and is re-read by the main loop. Our alignment
  /// actions live in `read_x_token` (`handle_template`), so without this gate
  /// `\ifnum1<\nb\\…\fi` inside a p/m tabular cell (tabularcalc.sty:428, a
  /// macro operand forcing the lookahead) broke the row mid-scan, and the
  /// false-branch skip then desynchronized the cell ("\noalign cannot be used
  /// here", then every group close of the table; tabularcalc ×3, floatrow-rus,
  /// fepslatex ≈ 200 errors; Perl clean). Batch 56bi. The same scan ends
  /// at a macro that peeks by `\futurelet` (`scan_stops_at_futurelet_peek`).
  static NUMBER_SCAN_DEPTH: Cell<u32> = const { Cell::new(0) };
  /// tex.web §389 `long_state=call`: the macro whose arguments are being read is not `\long` and its long-ness is
  /// TeX's ([`crate::definition::expandable::Expandable::checks_par`]), so a `\par` token in them ends the call
  /// (§392, §399; [`is_par_ending_argument`]). Set for the argument scan by [`set_scanner_status_checking_par`] and
  /// restored with the enclosing scan's, so a nested scan has its own.
  static PAR_ENDS_ARGUMENT: Cell<bool> = const { Cell::new(false) };
}

/// RAII marker for a number/dimension/glue scan (see `NUMBER_SCAN_DEPTH`).
/// Every `?`-return and every unwind past a reader runs the drop, so the
/// depth is back to what it was the moment the scan ends. The eTeX expression
/// evaluator (`etex.rs`) takes one too, for its own inter-operand reads
/// (etex.ch `scan_expr` treats a tab/row end the same).
pub struct NumberScan;
impl NumberScan {
  pub fn begin() -> Self {
    NUMBER_SCAN_DEPTH.with(|c| c.set(c.get() + 1));
    NumberScan
  }

  /// TeX never digests inside `scan_int`, but a binding can: calc's
  /// `\widthof` measures its box while `\makebox[…]`'s width is being
  /// scanned. The digestion is no part of the scan, so its own reads are at
  /// depth 0 (its alignment tabs act, its peeking macros peek) until the
  /// returned guard drops and gives the scan its depth back. Taken by the
  /// stomach's digestion entries (`stomach::digest`, `digest_next_body`).
  pub fn suspend() -> NumberScanSuspended {
    NumberScanSuspended(NUMBER_SCAN_DEPTH.with(|c| c.replace(0)))
  }
}
impl Drop for NumberScan {
  fn drop(&mut self) { NUMBER_SCAN_DEPTH.with(|c| c.set(c.get().saturating_sub(1))); }
}
/// The guard [`NumberScan::suspend`] returns: restores the suspended depth.
pub struct NumberScanSuspended(u32);
impl Drop for NumberScanSuspended {
  fn drop(&mut self) { NUMBER_SCAN_DEPTH.with(|c| c.set(self.0)); }
}
fn in_number_scan() -> bool { NUMBER_SCAN_DEPTH.with(|c| c.get() > 0) }

thread_static! {
  /// Control sequences emptied for printing whose value a quantity's operand still reads (tex.web §441: the token after
  /// the signs), with that value: the title-page deposit's fields (`\lx@deposit@maketitle`), set for its run.
  static OPERAND_VALUES: RefCell<Vec<(Token, Tokens)>> = RefCell::new(Vec::new());
}
thread_local! {
  /// Whether the scan is reading its operand's first token ([`OperandRead`]).
  static READING_OPERAND: Cell<bool> = const { Cell::new(false) };
}

/// RAII marker for the read of a quantity's operand head (`READING_OPERAND`): `scan_optional_signs`'s, and the
/// eTeX expression's factor (etex.ch `scan_expr`).
pub struct OperandRead(bool);
impl OperandRead {
  pub fn begin() -> Self {
    OperandRead(READING_OPERAND.replace(!OPERAND_VALUES.borrow().is_empty()))
  }
}
impl Drop for OperandRead {
  fn drop(&mut self) { READING_OPERAND.set(self.0); }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShorthandExpansion {
  Expand,
  Inert,
  Preserve,
}

thread_local! {
  /// How an expanding read handles active ASCII shorthands ([`InertShorthands`]).
  static INERT_SHORTHANDS: Cell<ShorthandExpansion> =
    const { Cell::new(ShorthandExpansion::Expand) };
}

/// RAII marker for semiverbatim expansion: `begin(true)` makes shorthands `OTHER` characters (keys/URLs, babel's
/// `\@safe@activestrue`, babel.sty:3629-3683), and `preserve()` leaves active shorthands unexpanded until digestion.
pub struct InertShorthands(ShorthandExpansion);
impl InertShorthands {
  /// Until dropped, an expanding read gives a shorthand as its character if `inert`, and expands it if not.
  pub fn begin(inert: bool) -> Self {
    let mode = if inert {
      ShorthandExpansion::Inert
    } else {
      ShorthandExpansion::Expand
    };
    InertShorthands(INERT_SHORTHANDS.replace(mode))
  }
  /// Until dropped, an expanding read keeps active ASCII shorthands unexpanded so they run during digestion.
  pub fn preserve() -> Self {
    InertShorthands(INERT_SHORTHANDS.replace(ShorthandExpansion::Preserve))
  }
}
impl Drop for InertShorthands {
  fn drop(&mut self) { INERT_SHORTHANDS.set(self.0); }
}
/// Override for an active shorthand during an expanding read, if any.
#[inline]
fn shorthand_in_a_key(token: &Token) -> Option<Token> {
  match INERT_SHORTHANDS.get() {
    ShorthandExpansion::Expand => None,
    ShorthandExpansion::Inert => token.inert_shorthand(),
    ShorthandExpansion::Preserve => token
      .inert_shorthand()
      .and_then(|_| (token.neutralize_specials(&[]) == *token).then_some(*token)),
  }
}

/// The guards of a read ahead of a quantity's operand that expands as the operand's does: an assignment's optional `=`
/// (tex.web §405 `scan_optional_equals`), the `by` of `\advance`, `\multiply` and `\divide` (§1236 `scan_keyword`),
/// whose first non-matching token is the operand's. Only while `OPERAND_VALUES` holds values (the deposit).
pub fn operand_lookahead() -> Option<(OperandRead, NumberScan)> {
  if OPERAND_VALUES.borrow().is_empty() {
    return None;
  }
  Some((OperandRead::begin(), NumberScan::begin()))
}

/// Give the control sequences `OPERAND_VALUES` holds, returning the ones given before.
pub fn set_operand_values(values: Vec<(Token, Tokens)>) -> Vec<(Token, Tokens)> {
  OPERAND_VALUES.replace(values)
}

/// The value an operand reads from `token`, while its meaning `defn` is still the empty macro it was made for printing.
#[cold]
fn operand_value(token: &Token, defn: &dyn Definition) -> Option<Tokens> {
  use crate::definition::ExpansionBody;
  let emptied = defn
    .get_parameters()
    .is_none_or(|p| p.get_parameters().is_empty())
    && match defn.get_expansion() {
      None => true,
      Some(ExpansionBody::Tokens(body)) => body.unlist_ref().is_empty(),
      Some(ExpansionBody::Closure(_)) => false,
    };
  if !emptied || !in_number_scan() {
    return None;
  }
  OPERAND_VALUES
    .borrow()
    .iter()
    .find(|(t, _)| t == token)
    .map(|(_, v)| v.clone())
}

/// Hoisted env probe for the LATEXML_DEBUG_FATAL diagnostics (shared seam in
/// `common::error`; read once so the per-token hot path pays one bool test).
static DEBUG_FATAL: LazyLock<bool> = LazyLock::new(debug_fatal_enabled);

fn fresh_gullet() -> Gullet {
  Gullet {
    token_limit: default_token_limit(),
    // Explicit: `#[derive(Default)]` would set this to 0 (guard active from the
    // first token). Graphics packages raise it at load (see
    // `raise_cycle_guard_activate`).
    cycle_guard_activate: CYCLE_GUARD_ACTIVATE,
    ..Gullet::default()
  }
}
thread_root! {
pub fn gullet_root() -> RefCell<Gullet> = RefCell::new(fresh_gullet());
}

/// Eagerly initialize this thread's gullet-phase per-thread roots
/// (`DEFERRED_COMMANDS`, `COLUMN_ENDS`, `GULLET`). Their initializers intern
/// `SymStr`s / build `Token`s via the arena, so force them AFTER
/// [`arena::force_init`](crate::common::arena::force_init) /
/// [`token::force_init`](crate::token::force_init). Forcing them at
/// conversion entry keeps them from initializing re-entrantly from within
/// another root's init mid-conversion — the macOS thread-local hazard
/// behind issue #217. No behavioral change on Linux.
pub(crate) fn force_init() {
  let _ = &*DEFERRED_COMMANDS;
  let _ = &*COLUMN_ENDS;
  gullet_root();
}

/// After `arena::reset`, in [`force_init`]'s order: the symbol constants pinned again (`false` if one differs, as
/// `token::repin_constants`), and a fresh gullet in place of the last conversion's.
pub(crate) fn repin_constants() -> bool {
  let same = deferred_commands() == *DEFERRED_COMMANDS
    && column_ends()
      .iter()
      .zip(COLUMN_ENDS.iter())
      .all(|(new, old)| new.0 == old.0);
  *gullet_root().borrow_mut() = fresh_gullet();
  same
}

/// An empty gullet and no `\csname` buffer, for a thread about to exit (`crate::shrink_thread_engine`).
pub(crate) fn shrink() {
  *gullet_root().borrow_mut() = Gullet::default();
  CS_NAME_BUFFER.with(|buffer| drop(buffer.take()));
}

macro_rules! gullet {
  () => {
    gullet_root().borrow()
  };
}
macro_rules! gullet_mut {
  () => {
    gullet_root().borrow_mut()
  };
}

/// Enter a scan at `status`, naming `warning_index` (the command TeX's runaway
/// message names: the macro whose arguments are read, the primitive whose text
/// is absorbed). tex.web saves and restores the status around such a scan;
/// the returned guard does the restoring.
pub fn set_scanner_status(
  status: ScannerStatus,
  warning_index: Option<Token>,
) -> ScannerStatusGuard {
  set_scanner_status_checking_par(status, warning_index, false)
}

/// [`set_scanner_status`] for a macro call's arguments, with `checks_par` its macro's
/// [`crate::definition::expandable::Expandable::checks_par`] (tex.web §389 `long_state`).
pub fn set_scanner_status_checking_par(
  status: ScannerStatus,
  warning_index: Option<Token>,
  checks_par: bool,
) -> ScannerStatusGuard {
  let mut gullet = gullet_mut!();
  ScannerStatusGuard {
    status:            std::mem::replace(&mut gullet.scanner_status, status),
    warning_index:     std::mem::replace(&mut gullet.warning_index, warning_index),
    runaway_argument:  gullet.runaway_argument.take(),
    par_ends_argument: PAR_ENDS_ARGUMENT.with(|c| c.replace(checks_par)),
    ended:             false,
  }
}

/// The current [`ScannerStatus`].
pub fn scanner_status() -> ScannerStatus { gullet!().scanner_status }

/// Whether a macro argument has run off the end of a file and the call is to
/// be abandoned (see [`FileEndRecovery::Abandoned`]); readers stop at once.
pub fn argument_runaway() -> bool { gullet!().runaway_argument.is_some() }

/// A reader stopping at a runaway argument puts in front of the runaway
/// tokens the ones it had read itself, so that [`abandon_runaway_call`] sees
/// the argument as it was read: a delimited reader's text before a brace group
/// that ran off, then the group's own.
pub fn note_runaway_tokens(mut read: Vec<Token>) {
  if let Some(Runaway::FileEnd(ref mut runaway)) = gullet_mut!().runaway_argument {
    read.append(runaway);
    *runaway = read;
  }
}

/// Whether `token`, read into a macro argument, ends the call: tex.web §392/§399 `cur_tok=par_token` — the control
/// sequence named `par`, whatever it means (a `\noexpand`ed one too) — while a non-`\long` macro's arguments are read.
pub fn is_par_ending_argument(token: &Token) -> bool {
  PAR_ENDS_ARGUMENT.with(Cell::get) && token.noexpand_shadowed().unwrap_or(*token) == T_CS!("\\par")
}

/// Abandon the call at the `\par` just read into its argument ([`is_par_ending_argument`]): the readers stop, and
/// [`abandon_runaway_call`] reports it and puts the `\par` back (tex.web §396); `inserted` as in [`Runaway::Paragraph`].
pub fn abandon_argument_at_par(par: Token, inserted: bool) {
  gullet_mut!().runaway_argument = Some(Runaway::Paragraph { par, inserted });
}

/// Whether `token`, read into a macro argument, is a `}` that ends the call (tex.web §392 `cur_tok<right_brace_limit`,
/// §395): a right brace met while a macro's arguments are read, delimited or not.
#[inline]
pub fn is_extra_brace_in_argument(token: &Token) -> bool {
  token.get_catcode() == Catcode::END && scanner_status() == ScannerStatus::Matching
}

/// Bound while a `.bib` is digested (latexml_engine bibtex.rs `{bibtex@bibliography}`), to each `{bib@entry}`'s key.
pub const BIB_FIELD_DATA: &str = "lx@bib@field@data";

/// Whether `brace`, a `}` met by a macro's argument scan, ends the argument in a `.bib` field ([`BIB_FIELD_DATA`]): put
/// back as tex.web §395 does, with a Warning and no `\par`. Taken as the argument (Perl's readArg, Gullet.pm:732) it was
/// the field's own (2604.15902 `\killpunct}`; OXIDIZED_DESIGN_DIVERGENCES #1335). A call cut again at the same `}`
/// makes no progress and is abandoned as in TeX ([`insert_par_at_extra_brace`]).
#[cold]
fn brace_ends_bib_argument(brace: Token) -> bool {
  let Some(key) = lookup_value(BIB_FIELD_DATA) else {
    return false;
  };
  let call = gullet!().warning_index;
  if !crate::stomach::note_cut_bib_argument(call, input_mark()) {
    return false;
  }
  let cs = call.map(|cs| cs.to_string()).unwrap_or_default();
  unread_one(brace);
  Warn!(
    "malformed",
    "}",
    s!(
      "Argument of {cs} has an extra }} in a field of bibliography entry '{key}'; the argument ends before it"
    )
  );
  true
}

/// A macro's argument scan met a `}` ([`is_extra_brace_in_argument`]): "Argument of \x has an extra }", the `}` put
/// back, and the `\par` TeX inserts returned as the reader's next token, the rest of the call read as a non-`\long`
/// macro's (tex.web §395 `long_state:=call`): a `\par` delimiter takes it, any other reader ends the call (§396).
pub fn insert_par_at_extra_brace(brace: Token) -> Result<Token> {
  let cs = gullet!().warning_index;
  let cs = cs.map(|cs| cs.to_string()).unwrap_or_default();
  unread_one(brace);
  PAR_ENDS_ARGUMENT.with(|c| c.set(true));
  Error!("unexpected", "}", s!("Argument of {cs} has an extra }}"));
  Ok(T_CS!("\\par"))
}

/// Set the token limit and reset progress. Returns previous (limit, progress) for restoration.
pub fn set_token_limit(limit: Option<u64>) -> (Option<u64>, u64) {
  let mut g = gullet_mut!();
  let prev = (g.token_limit, g.progress);
  g.token_limit = limit;
  g.progress = 0;
  g.full_read_at = 0;
  prev
}

/// An explicit token limit (the front end's `--token-limit`, latexml.sty's `tokenlimit`): kept as given, as
/// `LATEXML_TOKEN_LIMIT` is, where [`scale_token_limit_to_source`] would raise a limit below the source's scaled one.
pub fn fix_token_limit(limit: Option<u64>) {
  set_token_limit(limit);
  gullet_mut!().token_limit_fixed = true;
}

/// A spent token limit's budget, given back whole for the phases that finish a document kept after the Fatal (its
/// build, math parsing, rewrites): left spent, their first read raised it again and the run ended with no document. The
/// limit stays, so a loop they re-enter still ends there. Whether it was spent.
pub fn renew_spent_token_budget() -> bool {
  let mut g = gullet_mut!();
  let spent = g.token_limit.is_some_and(|limit| g.progress > limit);
  if spent {
    g.restart_progress();
  }
  spent
}

/// The most tokens one token list holds: the default pushback limit, and the bound of a list collected while it is
/// expanded ([`check_token_list`], `Parameter::digest`). TeX's own memory holds as many (texmf.cnf `main_memory`).
pub const TOKEN_LIST_LIMIT: usize = 5_000_000;

/// A list `len` tokens long, collected while its input is expanded: past [`TOKEN_LIST_LIMIT`] the expansion does not
/// end, where TeX stops too ("TeX capacity exceeded", tex.web §120). The other limits miss such a loop when its
/// pushback stays short and its period is longer than the cycle guard's.
#[inline]
pub fn check_token_list(len: usize) -> Result<()> {
  if len > TOKEN_LIST_LIMIT {
    return token_list_limit_fatal();
  }
  Ok(())
}

#[cold]
#[inline(never)]
fn token_list_limit_fatal() -> Result<()> {
  let msg = s!("Token list limit of {TOKEN_LIST_LIMIT} exceeded, infinite loop?");
  Fatal!(Timeout, Recursion, msg);
}

/// Drop what is left of the input opened over the first `mouths` mouths: the mouths above the one a
/// [`reading_from_mouth`] opened there closed, and that one's pushback emptied.
pub fn drop_input_above(mouths: usize) -> Result<()> {
  while mouth_depth() > mouths + 1 {
    close_mouth(true)?;
  }
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    runtime.pushback.clear();
    runtime.watch.note_len(0);
  }
  Ok(())
}

/// Set the pushback limit (maximum pushback stack size before fatal error).
pub fn set_pushback_limit(limit: Option<usize>) { gullet_mut!().pushback_limit = limit; }

/// How many tokens the gullet has read so far: at the end of a run, the
/// telemetry basis for `token_limit` / `CYCLE_GUARD_ACTIVATE`; during one, the
/// input a stretch of digestion consumed, for the stomach's box-cycle guard
/// (`stomach.rs` `cycle_guard_record`).
pub fn token_progress() -> u64 { gullet!().progress }

/// How many of the innermost Mouths [`read_position`] looks at: twice TeX's input levels ([`MAX_IN_OPEN`]).
const POSITION_MOUTHS: usize = 2 * (MAX_IN_OPEN + 1);

/// Where the input stands, for the stomach's box-cycle guard: the line and column of the last token read from each open
/// Mouth, folded (positions alone, of a bounded depth: a loop that opens or nests Mouths reads the same each turn, a file
/// read by each line of another does not; OD #1648), and how many tokens the same Mouths hold read and not yet used.
pub fn read_position() -> (u64, usize) {
  let g = gullet!();
  g.runtime
    .iter()
    .chain(g.mouthstack.iter())
    .take(POSITION_MOUTHS)
    .fold((0, 0), |(fold, pending): (u64, usize), rt| {
      let (line, column) = rt.mouth.last_token_start();
      let fold = (fold.rotate_left(7) ^ ((line as u64) << 32) ^ column as u64)
        .wrapping_mul(0xBF58_476D_1CE4_E5B9);
      (fold, pending + rt.pushback.len())
    })
}

/// Count `reads` tokens as read, where a run's reading is known without making it (the frontmatter's rehearsal of a
/// text it rehearsed before): [`progress`](Gullet::progress) stands where the run would leave it, its limits read again.
pub fn count_reads(reads: usize) {
  let mut g = gullet_mut!();
  g.progress = g.progress.saturating_add(reads as u64);
  g.full_read_at = 0;
}

/// A run of digestion's limit on the tokens it reads, until [`ReadBudget::end`]: the read past it fails, and so does
/// each one after, with an [`ErrorCategory::ReadBudget`](crate::common::error::ErrorCategory) error that is logged
/// nowhere and latches nothing, so whoever made the run ends it and the document goes on. The title-page check's runs
/// (latexml_engine sect05.rs `speculative_run_read`): a run's cost is bounded whatever the document's text does. The count is
/// the one [`progress`](Gullet::progress) keeps; the token limit, the deadline and the cycle guard read theirs as before.
#[must_use]
pub fn read_budget(reads: usize) -> ReadBudget {
  let mut g = gullet_mut!();
  let start = g.progress;
  g.read_budget_at = Some(start.saturating_add(reads as u64));
  g.read_budget_spent = false;
  g.full_read_at = 0;
  ReadBudget { start, reads }
}

/// What [`read_budget`] began; the budget is off once this is ended or dropped.
pub struct ReadBudget {
  start: u64,
  reads: usize,
}

impl ReadBudget {
  /// The run is over: how many tokens it read, and whether it read all it may. A run the budget ended counts as read
  /// what it read, as a run that finished does: the failed reads, and an inner [`reading_from_mouth`]'s reset of the
  /// count on the way out, leave no mark on [`progress`](Gullet::progress). A run that ended otherwise keeps the count
  /// as it found it. (A failed run's reset is that path's own.)
  pub fn end(self) -> ReadBudgetEnd {
    let mut g = gullet_mut!();
    let at = g.read_budget_at.unwrap_or(u64::MAX);
    // (`left` past `usize::MAX` leaves no read: the budget's own `reads` is a `usize`)
    let left = usize::try_from(at.saturating_sub(g.progress)).unwrap_or(usize::MAX);
    let reads = self.reads.saturating_sub(left);
    let over = g.read_budget_spent;
    if over {
      g.progress = self.start.saturating_add(reads as u64);
    }
    drop(g);
    ReadBudgetEnd { reads, over }
  }
}

impl Drop for ReadBudget {
  fn drop(&mut self) {
    let mut g = gullet_mut!();
    g.read_budget_at = None;
    g.read_budget_spent = false;
    g.full_read_at = 0;
  }
}

/// What [`ReadBudget::end`] tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadBudgetEnd {
  /// the tokens the run read
  pub reads: usize,
  /// it read all it may, and a read failed
  pub over:  bool,
}

/// Restore the token limit and progress from a previous set_token_limit call.
pub fn restore_token_limit(saved: (Option<u64>, u64)) {
  let mut g = gullet_mut!();
  g.token_limit = saved.0;
  g.progress = saved.1;
  g.full_read_at = 0;
}

macro_rules! runtime {
  () => {
    gullet_root().borrow_mut().runtime
  };
}

/// The runaway-token BACKSTOP's baseline: real runaways are cut far earlier
/// by the cycle guards / pushback limit / byte budget, so erring high costs
/// no detection latency. The heaviest measured legit arXiv paper is
/// math0402448 (amsart + xy-pic, 80.2M end-of-run progress under the
/// 2026-06-10 all-three-reader-loop accounting; the old "80M" figure
/// predated that multi-counting) and the former 400M ceiling was 5× that —
/// but the TeX Live doc corpus goes higher with NO loop: tikzlings-doc
/// (scrartcl, ~250 raw-pgf animal pictures through tcolorbox listings,
/// each box typeset twice) completes at a measured 444.5M
/// (`Debug:gullet:progress`, 2026-09-01, 30 KB main source so the
/// per-byte scaling never engaged), and finite O(n²) macro work goes
/// further still: circularglyphs-sample (xstring `\StrSubstitute` ×34 over
/// 600-char phrases, ~2.5G) and source2e (l3doc crossrefs over 46k
/// codelines, ~2G) both COMPLETE under `LATEXML_TOKEN_LIMIT=0` within the
/// 300 s budget where Perl times out, yet died at the former 1G with a
/// false "infinite loop?". 4G; raised, never lowered (a genuine loop is
/// still bounded — by this ceiling, by the `--timeout` wall clock, by the
/// cycle guards, and by the RSS cap). `LATEXML_TOKEN_LIMIT` overrides
/// (0 disables). Book-scale sources raise it proportionally per
/// conversion — see [`scale_token_limit_to_source`].
/// 20e9 = the 300 s sweep wall at the measured 65 M tok/s ceiling: at 4e9
/// the backstop fired at 61 s on lie-hasse's legitimate E8 poset figure
/// (completes at ~8e9 in 124 s with a 304 KB picture; pdflatex 83 s) and
/// mislabelled it "infinite loop" with a 39-byte XML. True loops are still
/// bounded by the wall clock, the cycle guards and the RSS cap.
pub const DEFAULT_TOKEN_LIMIT: u64 = 20_000_000_000;

/// Initialize the runaway-token backstop from the environment, falling back to
/// [`DEFAULT_TOKEN_LIMIT`].
fn default_token_limit() -> Option<u64> { default_token_limit_for(env_token_limit().as_deref()) }

/// `LATEXML_TOKEN_LIMIT`'s value, if set.
fn env_token_limit() -> Option<String> { std::env::var("LATEXML_TOKEN_LIMIT").ok() }

/// A `LATEXML_TOKEN_LIMIT` value as a number of tokens: one that is not a number counts as unset, both where the
/// backstop starts ([`default_token_limit_for`]) and where the source size raises it ([`scale_token_limit_for`]).
fn explicit_token_limit(value: Option<&str>) -> Option<u64> {
  value.and_then(|v| v.parse::<u64>().ok())
}

/// The backstop a `LATEXML_TOKEN_LIMIT` `value` gives: its number, `0` none, else [`DEFAULT_TOKEN_LIMIT`].
fn default_token_limit_for(value: Option<&str>) -> Option<u64> {
  match explicit_token_limit(value) {
    Some(0) => None,
    Some(n) => Some(n),
    None => Some(DEFAULT_TOKEN_LIMIT),
  }
}

/// Scale the runaway-token backstop to the SOURCE size — cumulatively, over
/// every file the conversion opens. The [`DEFAULT_TOKEN_LIMIT`] baseline is
/// sized for arXiv-scale inputs; a book-scale source legitimately expands
/// past it (witness: a 131 MB flat-index compilation died at the then-400M
/// ceiling mid-digestion with no loop in sight, at a measured ~3+
/// tokens/byte and paper-class documents measured up to ~160 tokens/byte;
/// l3doc's crossref pass over source2e's `.dtx`s ~1000/byte). ×1000/byte
/// keeps the ceiling finite — a true infinite loop still trips, and opens
/// no new files while it spins — while never LOWERING the baseline for
/// small documents. The bytes are summed over the main source AND
/// everything it `\input`s/`\DocInclude`s (every `Mouth::open_file`):
/// source2e.tex is a 15 KB driver over ~40 `.dtx` files (~2 MB), so the
/// driver-only sizing never engaged. A numeric `LATEXML_TOKEN_LIMIT`,
/// `--token-limit` or latexml.sty's `tokenlimit` ([`fix_token_limit`]) wins
/// unchanged (including 0 = disabled).
pub fn scale_token_limit_to_source(source_bytes: u64) {
  scale_token_limit_for(env_token_limit().as_deref(), source_bytes);
}

/// [`scale_token_limit_to_source`] under the `LATEXML_TOKEN_LIMIT` `value`.
fn scale_token_limit_for(value: Option<&str>, source_bytes: u64) {
  if explicit_token_limit(value).is_some() {
    return;
  }
  let mut gullet = gullet_mut!();
  if gullet.token_limit_fixed {
    return;
  }
  gullet.source_bytes_total = gullet.source_bytes_total.saturating_add(source_bytes);
  let scaled = gullet
    .source_bytes_total
    .saturating_mul(1000)
    .max(DEFAULT_TOKEN_LIMIT);
  if let Some(limit) = gullet.token_limit.as_mut() {
    *limit = (*limit).max(scaled);
  }
  gullet.full_read_at = 0;
}

/// Tell the setter watches whether the current mouth reads the document's own text
/// (`definition::origin::note_document_mouth`), after the mouth changed.
fn note_current_mouth(gullet: &Gullet) {
  crate::definition::origin::note_document_mouth(
    gullet
      .runtime
      .as_ref()
      .is_some_and(|rt| rt.mouth.is_document_text()),
  );
}

/// Initialize (or reset, if reentrant) a Gullet to its default empty state.
pub fn initialize_gullet() {
  let mut gullet = gullet_mut!();
  gullet.runtime = None;
  crate::definition::origin::note_document_mouth(false);
  gullet.mouthstack = VecDeque::new();
  gullet.pending_comments = VecDeque::new();
  // Fresh per-conversion backstop: a prior book-scale conversion in this
  // reused thread-local engine must not leak its scaled token limit into
  // the next document.
  gullet.token_limit = default_token_limit();
  gullet.token_limit_fixed = false;
  gullet.source_bytes_total = 0;
  // Fresh per-conversion progress + cycle-guard history (the engine is a
  // thread-local singleton reused across conversions in the test harness).
  gullet.progress = 0;
  gullet.cycle_guard.reset();
  crate::cycle_guard::reset_value_salt();
  // Reset the Cluster F expansion-depth counter + re-read its env limit
  // (independent thread-locals, no GULLET borrow — safe to call here).
  reset_expand_depth();
  // Restore the default activation floor: a prior tikz/xy conversion in this
  // reused thread-local engine must not leak its raised floor into the next doc.
  gullet.cycle_guard_activate = CYCLE_GUARD_ACTIVATE;
  gullet.full_read_at = 0;
  gullet.read_budget_at = None;
  gullet.read_budget_spent = false;
  gullet.ctx_serial = 0;
  gullet.ctx_next = 0;
  gullet.ctx_stack.clear();
  gullet.scanner_status = ScannerStatus::Normal;
  gullet.warning_index = None;
  gullet.runaway_argument = None;
  gullet.true_end_misses.clear();
  PAR_ENDS_ARGUMENT.with(|c| c.set(false));
}

/// Get the current location of input getting read
pub fn get_locator() -> Locator { get_locator_opt().unwrap_or_default() }

/// After Perl's `getLocator` (Gullet.pm:150-162): the innermost mouth with a source, else the first mouth of the
/// stack; `None` when there is neither (before the first mouth opens, or a sourceless one alone). Perl keeps the
/// last mouth its walk examined, so a sourceless mouth alone reports its own `String; line …` and an all-sourceless
/// stack ends on the outermost mouth; here the first case has no `at` line (the binding machinery's mouth, not the
/// document's, is the only one open) and the second takes the innermost (`front()`), as before. Porting Perl's
/// walk exactly is a logged follow-up (row R RHAILOCWALK); only the message text differs.
pub fn get_locator_opt() -> Option<Locator> {
  let gullet = gullet!();
  let mut runtime_opt = gullet.runtime.as_ref();
  let mut mouthstack_iter = gullet.mouthstack.iter();
  while runtime_opt.is_some() && runtime_opt.as_ref().unwrap().mouth.get_source().is_empty() {
    runtime_opt = mouthstack_iter.next();
  }
  // A Mouth's `get_locator` is `Option` (per the `Object` trait) but always `Some`.
  runtime_opt
    .or_else(|| gullet.mouthstack.front())
    .and_then(|runtime| runtime.mouth.get_locator())
}

/// `get_locator`'s accurate-start sibling (§1, docs/performance/SOURCE_PROVENANCE.md): same
/// mouthstack walk, but reads the mouth's `get_locator_from_start` (`from` = the
/// last token's captured start) instead of the heuristic `from`. Used for the
/// construct-START snapshot at constructor digest under `--source-map`.
pub fn get_locator_from_start() -> Locator {
  let gullet = gullet!();
  let mut runtime_opt = gullet.runtime.as_ref();
  let mut mouthstack_iter = gullet.mouthstack.iter();
  while runtime_opt.is_some() && runtime_opt.as_ref().unwrap().mouth.get_source().is_empty() {
    runtime_opt = mouthstack_iter.next();
  }
  if let Some(runtime) = runtime_opt {
    runtime.mouth.get_locator_from_start()
  } else if let Some(runtime) = gullet.mouthstack.front() {
    runtime.mouth.get_locator_from_start()
  } else {
    Locator::default()
  }
}

/// The location of the innermost mouth that reads a source (not a token string,
/// `Anonymous String`): where in the document a construct digested from a token
/// list stands — `\footnote{…}`'s or `\section{…}`'s line, rather than nowhere.
pub fn get_source_location() -> Option<String> {
  innermost_locator(false).map(|locator| s!("at {}", locator))
}

/// `\inputlineno`'s locator: the innermost TeX input level, past the token mouths an `Expand` opens (Perl's are
/// sourceless, Gullet.pm:150-156). `\scantokens`' pseudo-file is a level that counts its own lines (eTeX's
/// `pseudo_start` sets `line:=0`, pdftex.web:38551), so it stops the walk though it reads no named source.
pub fn get_input_locator() -> Locator { innermost_locator(true).unwrap_or_else(get_locator) }

/// The locator of the innermost mouth reading a source, or (`file_levels`) marked a file level by
/// [`mark_everyeof_mouth`].
fn innermost_locator(file_levels: bool) -> Option<Locator> {
  let gullet = gullet!();
  gullet
    .runtime
    .iter()
    .chain(gullet.mouthstack.iter())
    .find(|runtime| {
      let source = runtime.mouth.get_source();
      (file_levels && runtime.insert_everyeof)
        || (!source.is_empty() && source != "Anonymous String")
    })
    .and_then(|runtime| runtime.mouth.get_locator())
}

/// Comment-oriented location string, based on `get_locator`
pub fn get_location() -> String {
  let loc = get_locator();
  s!("at {}", loc)
}

/// A message's location (`Error`/`Warn`, `error::location_line`): the innermost mouth reading a named source, past the
/// token lists a binding digests (`digest()`'s "Anonymous String"), as Perl's `getLocator` walks past a sourceless
/// mouth (Gullet.pm:150-162; `\lx@empheq@box`); else [`get_locator_opt`]'s; `None` where it finds no mouth (a
/// `--preload`ed binding, the dump load), where Perl's message has no `at` line (Error.pm:623) instead of
/// `Locator::default`'s Rust file. A box's locator stays [`get_locator_opt`]'s, which `--source-map` reads.
pub fn get_location_opt() -> Option<String> {
  innermost_locator(false)
    .or_else(get_locator_opt)
    .map(|loc| s!("at {}", loc))
}

pub fn mouth_is_open(mouth: &Mouth) -> bool {
  let gullet = gullet!();
  if let Some(ref runtime) = gullet.runtime
    && mouth == &runtime.mouth
  {
    return true;
  }
  gullet
    .mouthstack
    .iter()
    .any(|runtime| &runtime.mouth == mouth)
}

/// Push the `tokens` back into the input stream to be re-read.
pub fn unread(tokens: Tokens) { unread_vec(tokens.unlist()); }
/// Unreads a single `Token` to the start of the token stream.
/// Perl: unread() always adjusts $ALIGN_STATE when unreading { or } tokens.
pub fn unread_one(token: Token) {
  match token.get_catcode() {
    Catcode::BEGIN => decrement_align_group_count(), // Retract scanned brace
    Catcode::END => increment_align_group_count(),
    _ => {},
  }
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    runtime.pushback.push(token);
  };
}
/// Push EXPANSION OUTPUT (macro bodies, conditional-branch replays, `\the`
/// results) to the start of the token stream WITHOUT touching the alignment
/// brace ledger.
///
/// tex.web distinguishes two insertion flavors: `back_input` (§325) RETRACTS
/// `align_state` for a brace token because that token was already counted
/// when scanned (`get_next` §342-344 counts every scanned brace, token lists
/// included §357); `begin_token_list` — how an expansion enters the input —
/// adjusts NOTHING, because expansion output was never scanned and its braces
/// will be counted when they are. Retracting never-scanned braces here is not
/// merely a transient skew: expl3 brace-tricks (`\if… { \else: } \fi:` under
/// `\exp_after:wN`, the l3tl replace machinery) legitimately push UNBALANCED
/// fragments whose skipped half was counted by the conditional skipper — the
/// Perl-style retract-everything protocol (Gullet.pm L343-358, which Perl
/// LaTeXML still has) then drifts `ALIGN_STATE` permanently negative and every
/// later `&` in the alignment goes stray (l3doc `{function}` manuals; repro:
/// `\tl_greplace_all:Nnn` + a protected macro emitting `&` inside a tabular
/// cell). See `cluster_package_guards::alignment_ledger_expansion_pushback`.
pub fn unread_expansion(tokens: Tokens) {
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    let tokens = tokens.unlist();
    runtime.pushback.reserve(tokens.len());
    for token in tokens.into_iter().rev() {
      runtime.pushback.push(token);
    }
  }
}

/// Push `tokens` to be read where the innermost `\input` file ([`mark_everyeof_mouth`]) ends, in its enclosing level,
/// after the file's own end code (`content::input_file_ended`); false when no such file is open.
pub fn unread_after_current_file(tokens: Tokens) -> bool {
  let mut gullet = gullet_mut!();
  let gullet = &mut *gullet;
  let mut levels = gullet
    .runtime
    .iter_mut()
    .chain(gullet.mouthstack.iter_mut());
  if !levels.any(|runtime| runtime.insert_everyeof) {
    return false;
  }
  let Some(enclosing) = levels.next() else {
    return false;
  };
  enclosing.pushback.extend(tokens.unlist().into_iter().rev());
  true
}

/// [`unread_substituted`] of arguments all read as tokens, each found where it is.
pub fn unread_substituted_args(
  body: &[Token],
  plan: &[crate::tokens::BodyPiece],
  args: &[crate::definition::argument::ArgWrap],
) {
  use crate::{definition::argument::ArgWrap, tokens::BodyPiece};
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    let pushback = &mut runtime.pushback;
    for piece in plan.iter().rev() {
      match *piece {
        BodyPiece::Run(start, end) => {
          pushback.extend(body[start as usize..end as usize].iter().rev().copied());
        },
        BodyPiece::Parameter(n) => {
          if let Some(ArgWrap::Tokens(arg)) = n.checked_sub(1).and_then(|i| args.get(i)) {
            pushback.extend(arg.unlist_ref().iter().rev().copied());
          }
        },
      }
    }
  }
}

/// [`unread_expansion`] of a macro body with its parameters substituted (`Tokens::substitute_parameters`),
/// without building the list first: tex.web `macro_call` (§390) puts the body on the input as stored and the
/// arguments where its `out_param`s are. The pieces go onto the pushback stack last first, each reversed;
/// `args[n - 1]` is parameter `#n`'s argument. The brace ledger is not touched, as for any expansion output.
pub fn unread_substituted(body: &[Token], plan: &[crate::tokens::BodyPiece], args: &[&[Token]]) {
  use crate::tokens::BodyPiece;
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    let pushback = &mut runtime.pushback;
    for piece in plan.iter().rev() {
      match *piece {
        BodyPiece::Run(start, end) => {
          pushback.extend(body[start as usize..end as usize].iter().rev().copied());
        },
        BodyPiece::Parameter(n) => {
          if let Some(arg) = n.checked_sub(1).and_then(|i| args.get(i)) {
            pushback.extend(arg.iter().rev().copied());
          }
        },
      }
    }
  }
}

/// `back_input`-style ledger retraction WITHOUT pushing anything: apply to
/// tokens that were READ through a counting reader and are about to be
/// RE-EMITTED as part of an expansion result (so they will be counted again
/// when rescanned). tex.web §368: `\expandafter` saves its first token and
/// `back_input`s it (§325 retracts a scanned brace) around the one-step
/// expansion, which enters as an unadjusted token list. A closure-style
/// expandable that returns previously-read tokens inside its expansion must
/// call this on that re-emitted portion, or every `{`/`}` passed through it
/// is double-counted (l3's `\exp_after:wN {` idiom drove the alignment
/// ledger positive and `&` went stray — see [`unread_expansion`]).
pub fn retract_scanned_brace(token: &Token) { retract_scanned_braces(std::slice::from_ref(token)); }

pub fn retract_scanned_braces(tokens: &[Token]) {
  for token in tokens {
    match token.get_catcode() {
      Catcode::BEGIN => decrement_align_group_count(),
      Catcode::END => increment_align_group_count(),
      _ => {},
    }
  }
}

/// Unreads a `Vec<Token>` to the start of the token stream
/// Perl: also adjusts ALIGN_STATE by retracting scanned braces (Gullet.pm lines 343-358).
/// Correct ONLY for tokens that were previously READ (and hence counted) —
/// for expansion output use [`unread_expansion`] (tex.web `begin_token_list`
/// flavor, which adjusts nothing).
pub fn unread_vec(tokens: Vec<Token>) { unread_iter(tokens.into_iter()) }

/// [`unread_vec`] of tokens the caller keeps.
pub fn unread_slice(tokens: &[Token]) { unread_iter(tokens.iter().copied()) }

/// [`unread_vec`] of the tokens `tokens` yields (a drain of a buffer kept for reuse).
fn unread_iter(tokens: impl DoubleEndedIterator<Item = Token> + ExactSizeIterator) {
  let mut level: i64 = 0;
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    // Reserve once, push each token in reverse-iteration order so the
    // first element of `tokens` ends up at the stack top. Same
    // semantics as the old VecDeque push_front loop, but without
    // per-element head-pointer arithmetic.
    runtime.pushback.reserve(tokens.len());
    for token in tokens.rev() {
      match token.get_catcode() {
        Catcode::BEGIN => level -= 1, // Retract scanned braces
        Catcode::END => level += 1,
        _ => {},
      }
      runtime.pushback.push(token);
    }
  }
  if level != 0 {
    set_align_group_count(align_group_count() + level as i32);
  }
}

//**********************************************************************
// Start reading tokens from a new Mouth.
// This pushes the mouth as the current source that $gullet->readToken (etc) will read from.
// Once this Mouth has been exhausted, readToken, etc, will return undef,
// until you call $gullet->closeMouth to clear the source.
// Exception: if $toplevel=1, readXToken will step to next source
// Note that a Tokens can act as a Mouth.
pub fn open_mouth(mouth: Mouth, autoclose: bool) {
  open_mouth_with(mouth, autoclose, BalancedBoundary::Transparent);
}

/// [`open_mouth`], choosing how a balanced read treats the new mouth's end.
///
/// Pass [`BalancedBoundary::Opaque`] whenever the mouth carries a self-contained
/// input rather than a continuation of the current line — see the type's docs.
pub fn open_mouth_with(mouth: Mouth, autoclose: bool, boundary: BalancedBoundary) {
  let mut gullet = gullet_mut!();
  if let Some(runtime) = gullet.runtime.take() {
    gullet.mouthstack.push_front(runtime);
  };
  gullet.runtime = Some(MouthRuntime {
    mouth,
    autoclose,
    boundary,
    insert_everyeof: false,
    eof_seen: false,
    file_hooks: None,
    pushback: Vec::with_capacity(128),
    watch: PushbackWatch::default(),
  });
  note_current_mouth(&gullet);
}

/// Mark the CURRENT mouth as an eTeX file level whose end inserts the
/// `\everyeof` token list (see [`MouthRuntime::insert_everyeof`]). Every
/// `\input` file mouth is marked (`content.rs::load_tex_content`), and so is
/// the `\scantokens` pseudo-file (`etex.rs`).
///
/// The mark also makes the mouth a TeX file level, of which at most [`MAX_IN_OPEN`] may be open at once: one more is
/// TeX's "TeX capacity exceeded, sorry [text input levels=15]" (tex.web §328), a Fatal. A macro that `\input`s the
/// file it is read from (`\def\x{\input loopf }\x`, loopf.tex holding `\x`) otherwise nested files without end.
pub fn mark_everyeof_mouth() -> Result<()> {
  let levels = {
    let mut gullet = gullet_mut!();
    if let Some(ref mut runtime) = gullet.runtime {
      runtime.insert_everyeof = true;
    }
    gullet
      .runtime
      .iter()
      .chain(gullet.mouthstack.iter())
      .filter(|r| r.insert_everyeof)
      .count()
  };
  if levels > MAX_IN_OPEN {
    Fatal!(
      Mouth,
      Recursion,
      s!("TeX capacity exceeded, sorry [text input levels={MAX_IN_OPEN}]")
    );
  }
  Ok(())
}

/// Mark the CURRENT mouth, a content file just opened, as one whose end runs `\InputIfFileExists`' code after
/// `\@@input` (latex.ltx:19670-19673), decided when the file ends as TeX reads it then (`content::input_file_ended`).
pub fn mark_file_hooks_mouth(end: FileHooksEnd) {
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    runtime.file_hooks = Some(end);
  }
}

pub fn close_mouth(forced: bool) -> Result<()> {
  let mut shift_from_mouthstack = false;
  let mut error_has_more_input = false;
  if let Some(ref mut runtime) = runtime!()
    && !forced
    && (!runtime.pushback.is_empty() || runtime.mouth.has_more_input())
  {
    error_has_more_input = true
  }
  if error_has_more_input {
    let next = match read_token()? {
      Some(t) => t.stringify(),
      None => String::from("Empty"),
    };
    let message = s!("Closing mouth with input remaining '{}'", next);
    Error!("unexpected", next, message);
  }
  let mut wants_everyeof = false;
  let mut file_hooks = None;
  {
    let mut gullet = gullet_mut!();
    if let Some(ref mut runtime) = gullet.runtime {
      runtime.mouth.finish();
      file_hooks = runtime.file_hooks.take();
      // A FORCED close is error-recovery/cleanup (`reading_from_mouth`
      // teardown) — never a file end, so it must not inject the payload
      // into a recovery stream.
      wants_everyeof = runtime.insert_everyeof && !forced && !runtime.eof_seen;
      shift_from_mouthstack = true;
    }
    if shift_from_mouthstack {
      gullet.runtime = gullet.mouthstack.pop_front();
      note_current_mouth(&gullet);
    }
  }
  if let Some(end) = file_hooks {
    crate::binding::content::input_file_ended(&end, forced)?;
  }
  // Insurance for a marked mouth closed before it ever ran dry (a forced
  // teardown is excluded above, and `\endinput` sets `eof_seen`): insert the
  // payload where reading continues. Token-identity preserved — expansion
  // flavor push.
  if wants_everyeof
    && let Some(RegisterValue::Tokens(eof_toks)) = internal_register_value("\\everyeof")
    && !eof_toks.is_empty()
  {
    unread_expansion(eof_toks);
  }
  Ok(())
}
/// A file has just ended under the current read: tex.web §362 closes it and
/// calls §336 `check_outer_validity`, which, when the [`ScannerStatus`] is not
/// normal, reports the runaway (§338 "File ended while scanning definition /
/// use / preamble / text of \cs") and inserts the tokens that should lead to
/// recovery (§339).
///
/// Only an autoclose file level with an enclosing input ends like this: an
/// `\input` file, a file held in memory (filecontents, an `\openout` file),
/// catchfile's opener ([`crate::mouth::Mouth::is_file_level`]). A package or
/// class read through `reading_from_mouth` (not autoclose) and the main
/// document keep Perl's stop at their end; string mouths (`\scantokens`,
/// RawTeX) are no file levels (`read_balanced` crosses them).
///
/// - `defining`, `absorbing`: a `}` — the definition or text ends at the
///   file's end and the enclosing input goes on;
/// - `aligning`: `\cr` and `}` — the preamble, and with it the alignment, ends;
/// - `matching`: TeX inserts `\par` with `long_state:=outer_call`, and
///   `macro_call` abandons the call and drops its arguments on reading it
///   (§392 "Report a runaway argument and abort", which consumes the `\par`).
///   Modelled without the token: [`FileEndRecovery::Abandoned`] marks
///   [`argument_runaway`] and the reader stops; the report and the file's
///   close wait for the call ([`abandon_runaway_call`]), which alone knows
///   whether TeX would have stopped earlier, at a `\par`. Until then the ended
///   file stays current, so a reader loop that does not look at the mark meets
///   the same end again rather than reading on into the enclosing input.
///
/// The inserted tokens enter as `ins_list` inserts them, as input never
/// scanned (`unread_expansion`): the brace ledger counts the `}` when it is
/// read, which balances the definition's opening `{`.
pub fn recover_at_file_end() -> Result<FileEndRecovery> {
  let (status, warning_index, file_end, runaway) = {
    let gullet = gullet!();
    let file_end = !gullet.mouthstack.is_empty()
      && gullet
        .runtime
        .as_ref()
        .is_some_and(|r| r.autoclose && r.mouth.is_file_level());
    (
      gullet.scanner_status,
      gullet.warning_index,
      file_end,
      gullet.runaway_argument.is_some(),
    )
  };
  if status == ScannerStatus::Normal || !file_end {
    return Ok(FileEndRecovery::NotARunaway);
  }
  if status == ScannerStatus::Matching {
    // Met again by a reader that went on, the same end is the same runaway.
    if !runaway {
      gullet_mut!().runaway_argument = Some(Runaway::FileEnd(Vec::new()));
    }
    return Ok(FileEndRecovery::Abandoned);
  }
  let of = warning_index.map(|cs| s!(" of {cs}")).unwrap_or_default();
  let message = s!("File ended while scanning {}{of}", status.scanning_what());
  Error!("expected", "}", message);
  close_mouth(false)?;
  unread_expansion(if status == ScannerStatus::Aligning {
    // TeX inserts `frozen_cr` (§339), the primitive whatever `\cr` means now:
    // the engine's `\lx@frozen@cr`, a `\let` copy of the primitive taken when
    // `\cr` is defined (tex_tables.rs), so an author's `\def\cr` does not run
    // here (`is_column_end` takes the copy for `\cr`). Guard:
    // `perfect_kernel_batch65::file_end_in_a_preamble_inserts_the_frozen_cr`.
    let frozen_cr = T_CS!("\\lx@frozen@cr");
    let cr = if with_meaning(&frozen_cr, |defn| defn.is_some()) {
      frozen_cr
    } else {
      T_CS!("\\cr")
    };
    Tokens!(cr, T_END!())
  } else {
    Tokens!(T_END!())
  });
  Ok(FileEndRecovery::Inserted)
}

/// [`recover_at_file_end`] for a reader of macro arguments only (a single
/// token, a delimited argument; tex.web §392): whether the call is abandoned.
/// At any other status such a reader keeps its own end-of-input behaviour.
pub fn argument_ran_off_a_file() -> Result<bool> {
  Ok(
    scanner_status() == ScannerStatus::Matching
      && recover_at_file_end()? == FileEndRecovery::Abandoned,
  )
}

/// Abandon the call of `cs` whose argument ran off the end of a file, given
/// the `runaway` tokens it had read ([`ScannerStatusGuard::end_taking_runaway_argument`]).
///
/// TeX checks every token of a non-`\long` macro's argument for `\par`
/// (tex.web §392, §399) and at the first one abandons the call, "Paragraph
/// ended before \cs was complete", putting the `\par` back (§396
/// `back_error`): the call and its argument up to there are dropped, and the
/// rest is read again. The readers make that check while they read for a
/// macro whose long-ness is TeX's ([`Runaway::Paragraph`]); for LaTeXML's own
/// macros (Perl's `isLong` is stored, Expandable.pm:46, and never read) it is
/// made here, on the runaway only: the argument ran to the file's end, past
/// the `\par` where TeX stopped, and without the check the call would drop
/// everything after it too. The tokens from that `\par` on go back into the
/// file, which then ends later, under the enclosing scan.
///
/// Otherwise (a `\long` macro, or no `\par`) it is the file's end: "File ended
/// while scanning use of \cs" (§338-339), and the file is closed now, as
/// tex.web §362 closes it (`end_file_reading`) before recovering, so the next
/// read is from the enclosing input (`\expandafter\a\foo{…` gives `\a` the
/// next token after `\input`).
pub fn abandon_runaway_call(
  cs: Token,
  is_long: bool,
  checks_par: bool,
  runaway: Runaway,
) -> Result<()> {
  let runaway = match runaway {
    // The reader stopped at the `\par` (tex.web §392, §399): report it and put back only the `\par` (§396
    // `back_error`); the arguments read so far are dropped with the call.
    // The token goes back as TeX's `cur_tok`: a `\noexpand`ed `\par` without its mark (§358).
    Runaway::Paragraph { par, .. } => {
      Error!(
        "unexpected",
        "\\par",
        s!("Paragraph ended before {cs} was complete")
      );
      let par = if par.noexpand_shadowed().is_some() {
        T_CS!("\\par")
      } else {
        par
      };
      unread_expansion(Tokens!(par));
      return Ok(());
    },
    // The put-back is still in the input, read on after the call (§392 drops the argument; Perl reads it on).
    Runaway::TrueEnd { first: true } => {
      Error!(
        "expected",
        "\\par",
        s!("File ended while scanning use of {cs}")
      );
      return Ok(());
    },
    Runaway::TrueEnd { first: false } => {
      Info!(
        "expected",
        "\\par",
        s!("File ended while scanning use of {cs} again")
      );
      return Ok(());
    },
    Runaway::FileEnd(tokens) => tokens,
  };
  let par = T_CS!("\\par");
  // A macro that checks while it reads met no `\par` it should stop at (only one a delimiter accepted): the
  // file's end. The others are checked here, on the runaway only.
  match runaway
    .iter()
    .position(|t| !is_long && !checks_par && *t == par)
  {
    Some(at) => {
      Error!(
        "unexpected",
        "\\par",
        s!("Paragraph ended before {cs} was complete")
      );
      // Never scanned, as far as the brace ledger knows: the readers
      // retracted the argument's braces when they stopped.
      unread_expansion(Tokens::new(runaway[at..].to_vec()));
    },
    None => {
      Error!(
        "expected",
        "\\par",
        s!("File ended while scanning use of {cs}")
      );
      // Only the file that ended: still current, nothing left in it.
      let ended_file = {
        let mut gullet = gullet_mut!();
        let has_parent = !gullet.mouthstack.is_empty();
        gullet.runtime.as_mut().is_some_and(|r| {
          has_parent
            && r.autoclose
            && r.mouth.is_file_level()
            && r.pushback.is_empty()
            && !r.mouth.has_more_input()
        })
      };
      if ended_file {
        close_mouth(false)?;
      }
    },
  }
  Ok(())
}

/// Read the arguments of a call of `cs` with `read`, as tex.web §389-391 `macro_call` reads a macro's (`is_long`,
/// `checks_par` as [`abandon_runaway_call`] takes them): `None` when the call is abandoned there, or `read` gave none.
pub fn read_call_arguments_of<T>(
  cs: Token,
  is_long: bool,
  checks_par: bool,
  read: impl FnOnce() -> Result<Option<T>>,
) -> Result<Option<T>> {
  let matching = set_scanner_status_checking_par(ScannerStatus::Matching, Some(cs), checks_par);
  let args = read()?;
  match matching.end_taking_runaway_argument() {
    None => Ok(args),
    Some(runaway) => {
      abandon_runaway_call(cs, is_long, checks_par, runaway)?;
      Ok(None)
    },
  }
}

/// This flushes a mouth so that it will be automatically closed, next time it's read
/// Corresponds to TeX's \endinput
pub fn flush_mouth() {
  if let Some(ref mut runtime) = runtime!() {
    // Collect remaining mouth tokens in mouth order (t1, t2, t3, …),
    // then splice them into the stack's BOTTOM in reverse order so
    // that after the stack's existing top is popped, the mouth tokens
    // come out in the original mouth order (t1 first, then t2, …).
    // Only the current line's: a comment ends it, and with source comments off (OD #2) the Mouth reads past a `%` to
    // the next line, whose tokens TeX never reads (tex.web §362). atbegshi.sty:557's
    // `\AtBegShi@AbortIfUndefined{AtBeginDocument}%`, whose `\endinput` comes from the macro's expansion, read on
    // into line 558 under the restored `@` catcode (`\AtBegShi` undefined, the file's definitions unbalanced: math0305287, a
    // plain TeX paper loading pstricks through pgfutil-plain.def; guard
    // `perfect_kernel_batch65f::endinput_from_a_macro_ends_the_file_at_the_line`).
    let line = runtime.mouth.line_number();
    let mut trailer: Vec<Token> = Vec::new();
    while !runtime.mouth.is_eol() {
      if let Some(token) = runtime.mouth.read_token() {
        if runtime.mouth.line_number() != line {
          break;
        }
        trailer.push(token);
      }
    }
    if !trailer.is_empty() {
      trailer.reverse();
      // (every token the pushback held moves up a slot: as if read, for the input marks)
      runtime.watch.note_len(0);
      runtime.pushback.splice(0..0, trailer);
    }
    // Stop reading (clear buffers, close file) but do NOT restore catcodes.
    // Catcodes are restored by close_mouth → finish() when the mouth is
    // properly popped from the stack.
    runtime.mouth.stop_reading();
    // eTeX inserts `\everyeof` only when a file really ends: `\endinput` sets
    // `force_eof`, and §362 then ends the file without the list (pdflatex
    // `[X]` for `X\endinput`; the payload came out as `[X[EOF]]`). Guard:
    // `noexpand_input_ends::endinput_does_not_insert_everyeof`.
    runtime.eof_seen = true;
  }
}

//**********************************************************************
// Low-level readers: read token, read expanded token
//**********************************************************************
// # Get the next pending comment token (if any)
pub fn get_pending_comment() -> Option<Token> { gullet_mut!().pending_comments.pop_front() }

/// Queue sizes `(mouthstack, pending_comments)` — pass-1 streaming telemetry.
pub fn queue_sizes() -> (usize, usize) {
  let gullet = gullet!();
  (gullet.mouthstack.len(), gullet.pending_comments.len())
}

/// Note that every char (token) comes through here (maybe even twice, through args parsing),
/// So, be Fast & Clean!  This method only reads from the current input stream (Mouth).
fn handle_template(
  alignment: RefMut<Alignment>,
  token: Token,
  vtype: &str,
  hidden: bool,
) -> Result<()> {
  //  Append expansion to end!?!?!?!
  let _token_guard = local_current_token_guard(token);
  set_align_group_count(1000000);
  // ### NOTE: Truly fishy smuggling w/ \lx@hidden@cr
  let payload = if (vtype == "cr") && hidden {
    // \lx@hidden@cr gets an argument as payload!!!!!
    Some(read_arg(ExpansionLevel::Off)?)
  } else {
    None
  };
  unread_vec(column_end_tokens(&alignment, token, vtype, payload));
  Ok(())
}

/// What [`handle_template`] puts back for the column end `token` of type `vtype`, in reading order: the current
/// column's v-part ([`Alignment::get_column_after`]; tex.web §789), `token`, its `payload` in braces (a hidden
/// `\cr`'s argument), then `\lx@alignment@row@after` for a row end in a row. The conditional skip's dry run
/// ([`input_closes_conditional`]) reads the same tokens.
fn column_end_tokens(
  alignment: &Alignment,
  token: Token,
  vtype: &str,
  payload: Option<Tokens>,
) -> Vec<Token> {
  let mut tokens = alignment.get_column_after().unlist();
  tokens.push(token);
  if let Some(arg) = payload {
    tokens.push(T_BEGIN!());
    tokens.extend(arg.unlist());
    tokens.push(T_END!());
  }
  if (vtype == "cr" || vtype == "crcr")
    && alignment.is_in_row()
    && !alignment.current_row().is_some_and(|row| row.is_pseudo())
  {
    tokens.push(T_CS!("\\lx@alignment@row@after"));
  }
  tokens
}

/// Where a combined read ([`read_internal_token_checked`]) routes COMMENT
/// tokens: the shared `pending_comments` queue (`read_token` / `read_x_token` /
/// `read_next_conditional`) or straight into a caller-owned buffer
/// (`read_balanced`, which keeps comments in its result).
enum CommentSink<'a> {
  Pending,
  Into(&'a mut Vec<Token>),
}

/// Outcome of [`read_internal_token_checked`].
enum CheckedRead {
  /// The gullet has no runtime — early shutdown / recovery from a fatal
  /// error. Treated as end-of-input instead of panicking. Driver: 2404.06289
  /// (natbib \NAT@@wrout cascade landed here after the conversion was already
  /// in error-recovery mode).
  NoRuntime,
  /// The current mouth(s) yielded no token (exhausted); the caller decides
  /// whether an autoclose boundary may be crossed.
  Exhausted,
  /// The next token, already progress-counted and cycle-fingerprinted.
  Tok(Token),
}

/// Duty cycle for the ACTIVE cycle guard (`progress` above the activation
/// floor): fingerprint + scan only [`CYCLE_GUARD_DUTY_ON`] of every
/// [`CYCLE_GUARD_DUTY_PERIOD`] tokens. A genuine infinite expansion loop is
/// *persistent*, so scanning periodic windows still detects it — worst case
/// one duty period plus a ring fill later (~36k tokens), five orders of
/// magnitude before the 20G `token_limit` backstop — while a legitimately
/// huge healthy stream (pgfplots data plots routinely read 200M+ tokens, past
/// even the raised graphics floor) stops paying a per-token fingerprint tax
/// for the whole remainder of the run (`cycle_guard_checkpoint` was 6.07% of
/// self-time on witness 2405.14114 before duty-cycling). The ring is reset at
/// each ON-window start so a window never straddles an OFF gap (no cross-gap
/// phase artifacts). The ON width covers the ring capacity
/// (`MAX_WINDOW × REPEAT = 3200`) plus detection cadence (`CHECK_EVERY`) for
/// every period, so any loop already running at an ON-window start is caught
/// within that same window; both widths doubled with `MAX_WINDOW` 10 → 32, so
/// the fingerprinted share stays 1/8. Bursts that end on their own inside an
/// OFF window are, by definition, not infinite loops — the guard's only target.
const CYCLE_GUARD_DUTY_PERIOD: u64 = 32_768; // power of two (masked below)
const CYCLE_GUARD_DUTY_ON: u64 = 4_096;
const _: () = assert!(
  CYCLE_GUARD_DUTY_ON > (crate::cycle_guard::need(crate::cycle_guard::MAX_WINDOW) + 256) as u64
);

/// Per-token combined step for all FOUR reader loops (`read_token`,
/// `read_x_token`, `read_balanced`, `read_next_conditional`): resource
/// checkpoint, low-level pushback/mouth read, and (duty-cycled) cycle-guard
/// fingerprint in ONE `GULLET` borrow. The loops are siblings, NOT a
/// delegation chain, so each runs this same step — otherwise full-expansion
/// paths (`\edef`, csname construction, conditional skipping) bypass every
/// gullet guard and a runaway grinds to the watchdog (gap found on
/// math0402448). Previously three separate borrows per token
/// (`read_resource_checkpoint` → `read_internal_token` →
/// `cycle_guard_checkpoint`, together ~10% of self-time on the pgfplots
/// witness 2405.14114); the single borrow is the point of the merge.
///
/// Resource accounting:
/// - `progress` counts UNCONDITIONALLY: the cycle guard's activation gate
///   feeds off it, so nesting the increment inside the token-limit branch
///   made `LATEXML_TOKEN_LIMIT=0` (and `set_token_limit(None)` during format
///   init) silently disable the cycle guard as well — exactly when an
///   operator disables the limit to let a big document through is when the
///   loop guard matters most. (PR #249 review P2-5.) Only the limit
///   COMPARISON stays conditional.
/// - Limit breaches Fatal via the `#[cold]` outlined helpers below, with the
///   borrow dropped first (`Fatal!` runs error machinery). A breach consumes
///   no token: the read is skipped, exactly as when the old checkpoint fired
///   before the read.
///
/// Cycle guard: fingerprints the token AS READ (before alignment /
/// `\dont_expand` special-casing), so the guard sees the same stream
/// regardless of which loop reads it. The reading-context serial is mixed
/// into the fingerprint (see `Gullet::ctx_serial`) so windows never match
/// across `reading_from_mouth` contexts; a token read from the Mouth (input,
/// not expansion output) also carries its source position. Activation is gated on
/// `progress > cycle_guard_activate` AND the duty window above.
#[inline]
fn read_internal_token_checked(sink: CommentSink) -> Result<CheckedRead> {
  {
    let mut borrow = gullet_mut!();
    let g: &mut Gullet = &mut borrow;
    // The usual read: nothing is due at this count (`full_read_at`), and the token on top of the pushback is an
    // ordinary one. It does exactly what the full read does in that case, without testing each thing that isn't due.
    // (The input marks' floor, `PushbackWatch`, is its emptiness test: 0 with no live mark; a read at or below it is
    // the full read's, which tells the watch.)
    if g.progress + 1 < g.full_read_at
      && (matches!(sink, CommentSink::Pending) || g.pending_comments.is_empty())
      && let Some(rt) = g.runtime.as_mut()
      && g
        .pushback_limit
        .is_none_or(|limit| rt.pushback.len() <= limit)
      && rt.pushback.len() > rt.watch.floor
      && let Some(&token) = rt.pushback.last()
      && !matches!(token.get_catcode(), Catcode::COMMENT | Catcode::MARKER)
    {
      rt.pushback.pop();
      g.progress += 1;
      return Ok(CheckedRead::Tok(token));
    }
  }
  read_internal_token_full(sink)
}

/// [`read_internal_token_checked`] in full, whatever is due: see that function's documentation above.
#[inline(never)]
fn read_internal_token_full(mut sink: CommentSink) -> Result<CheckedRead> {
  enum Breach {
    TokenLimit(u64),
    PushbackLimit(usize),
    Cycle(usize, Token),
    Deadline,
    ReadBudget,
  }
  let mut breach: Option<Breach> = None;
  let mut outcome = CheckedRead::Exhausted;
  {
    let mut borrow = gullet_mut!();
    let g: &mut Gullet = &mut borrow;
    if g.runtime.is_none() {
      return Ok(CheckedRead::NoRuntime);
    }
    g.progress += 1;
    if g.progress >= g.full_read_at {
      g.full_read_at = g.next_full_read();
    }
    // (`next_due_read` stands in for these tests on the fast path, and `token_limit_tests::is_due` spells them: change
    // all three together.)
    let rt = g.runtime.as_mut().unwrap();
    if let Some(limit) = g.token_limit
      && g.progress > limit
    {
      breach = Some(Breach::TokenLimit(limit));
    } else if let Some(limit) = g.pushback_limit
      && rt.pushback.len() > limit
    {
      breach = Some(Breach::PushbackLimit(limit));
    } else if g.progress & DEADLINE_CHECK_MASK == 0 && crate::stomach::conversion_deadline_passed()
    {
      // The cooperative conversion deadline (`stomach::set_timeout`), checked here too: an expansion that never
      // returns to a digestion loop never met it, and only a process watchdog, where one is armed, ended the run
      // (OD #538).
      breach = Some(Breach::Deadline);
    } else if g.read_budget_at.is_some_and(|at| g.progress > at) {
      g.read_budget_spent = true;
      breach = Some(Breach::ReadBudget);
    } else {
      // Duty-cycled guard activation, computed BEFORE the read: the phase —
      // and the ON-window-start ring reset — depends only on `progress`,
      // which is already final for this iteration. An Exhausted read landing
      // exactly on phase 1 must still reset the ring, or the next window
      // would splice onto the previous ON-window's history (adversarial-
      // review finding, 2026-07-29).
      let duty_on = g.progress > g.cycle_guard_activate && {
        let phase = (g.progress - g.cycle_guard_activate) & (CYCLE_GUARD_DUTY_PERIOD - 1);
        if phase == 1 {
          // ON-window start: drop any pre-gap history.
          g.cycle_guard.reset();
        }
        (1..=CYCLE_GUARD_DUTY_ON).contains(&phase)
      };
      if let CommentSink::Into(ref mut out) = sink {
        // read_balanced keeps comments in its result: flush comments stashed
        // by earlier reads before reading fresh ones (same order as the old
        // inline loop's `pending_comments` drain at its top).
        if !g.pending_comments.is_empty() {
          out.extend(g.pending_comments.drain(..));
        }
      }
      // The raw read: pushback first, then the current Mouth. COMMENT tokens
      // go to the sink, MARKER tokens are handled inline (handle_marker only
      // touches the align-count thread-locals, never GULLET — it already ran
      // under this borrow in the old `read_internal_token`). `route` is the
      // shared per-token filter: `Some(t)` = a real token, `None` = consumed
      // (comment/marker).
      let pending = &mut g.pending_comments;
      let mut route = |t: Token| -> Option<Token> {
        match t.get_catcode() {
          Catcode::COMMENT => {
            match sink {
              CommentSink::Pending => pending.push_back(t),
              CommentSink::Into(ref mut out) => out.push(t),
            }
            None
          },
          Catcode::MARKER => {
            handle_marker(t);
            None
          },
          _ => Some(t),
        }
      };
      let mut next_token: Option<Token> = None;
      while let Some(t) = rt.pushback.pop() {
        if let Some(t) = route(t) {
          next_token = Some(t);
          break;
        }
      }
      rt.watch.note_len(rt.pushback.len());
      // Whether the token is expansion output (the pushback, `\everyeof`'s tokens included) rather than the current
      // Mouth's own input, for the cycle guard below.
      let mut expanded = next_token.is_some();
      if next_token.is_none() {
        while let Some(t) = rt.mouth.read_token() {
          if let Some(t) = route(t) {
            next_token = Some(t);
            break;
          }
        }
      }
      // eTeX file end (tex.web §362 + etex.ch `every_eof`): the first time a
      // marked mouth runs dry, its `\everyeof` tokens are read AS THE FILE'S
      // LAST TOKENS — pushed at this level, before the mouth closes. Token
      // identity preserved (l3tl's rescan quarks, xint's captures). spreadtab
      // 's `\ST_scan_func_arg` (spreadtab.sty:1493-1504) ends its `\scantokens`
      // scan on `\everyeof{\ST_nil}`; a parent-level insertion after the close
      // (the earlier designs) reached a nested scan in the enclosing stream.
      if next_token.is_none() && rt.insert_everyeof && !rt.eof_seen {
        rt.eof_seen = true;
        if let Some(RegisterValue::Tokens(eof_toks)) = internal_register_value("\\everyeof")
          && !eof_toks.is_empty()
        {
          rt.pushback.extend(eof_toks.unlist().into_iter().rev());
          while let Some(t) = rt.pushback.pop() {
            if let Some(t) = route(t) {
              next_token = Some(t);
              expanded = true;
              break;
            }
          }
          rt.watch.note_len(rt.pushback.len());
        }
      }
      if let Some(token) = next_token {
        // Record BEFORE the activation gate: the ring is also what the
        // token-limit fatal dumps, and that fatal fires precisely for
        // runaways the cycle guard never recognised — which includes ones
        // that trip a lowered `LATEXML_TOKEN_LIMIT` before the guard ever
        // activates. Gating the ring on activation left it empty in exactly
        // that case. Debug-only, so free in production.
        if *DEBUG_FATAL {
          DEBUG_RECENT_TOKENS.with(|ring| {
            let mut ring = ring.borrow_mut();
            if ring.len() >= 512 {
              ring.pop_front();
            }
            ring.push_back(format!("{token:?}"));
          });
        }
        if duty_on {
          // Mix the reading-context serial into the fingerprint (see the
          // `Gullet::ctx_serial` field doc): tokens read in different
          // `reading_from_mouth` contexts can then never form a matching
          // window, scoping cycle detection to ONE expansion context
          // without destroying the outer context's history. The multiplier
          // spreads the serial across the hash bits (splitmix64's odd
          // constant).
          //
          // A token read from the Mouth is input, which advances: its fingerprint also carries where it starts in
          // the file (line, column), so a file's repeated text is no period. Fingerprinted by meaning alone, it was a
          // loop once the activation floor was passed: 1009.1698's gnuplot label file, 626 lines of
          // `\color{black}%` read as one argument with the pushback empty, a window of 8 tokens "repeated 100+ times"
          // (repro expansion-primitives/cycle_guard_repeated_file_input.tex). A loop that re-reads the same text
          // through a new Mouth reads it at the same places every period, and is still one (a nesting one, as
          // `\def\x{\scantokens{\x}}`, stops first at TeX's input-level limit, `mark_everyeof_mouth`).
          //
          // The register values read since the last token ([`crate::cycle_guard::note_value`]) go in too: a counter
          // loop re-reads the same tokens with a new `\n` each period (`\loop … \ifnum\n<N \repeat`, ~25 tokens), and
          // is finite.
          let mut fp = token.cycle_fingerprint()
            ^ g.ctx_serial.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ crate::cycle_guard::take_value_salt().wrapping_mul(0x94D0_49BB_1331_11EB);
          if !expanded {
            let (line, column) = rt.mouth.last_token_start();
            fp ^= (((line as u64) << 32) ^ column as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
          }
          if let Some(period) = g.cycle_guard.push(fp, rt.pushback.len()) {
            breach = Some(Breach::Cycle(period, token));
          }
        }
        if breach.is_none() {
          outcome = CheckedRead::Tok(token);
        }
      }
    }
  }
  // Borrow dropped; cold outlined fatal paths only from here on.
  match breach {
    None => Ok(outcome),
    Some(Breach::TokenLimit(limit)) => token_limit_fatal(limit),
    Some(Breach::PushbackLimit(limit)) => pushback_limit_fatal(limit),
    Some(Breach::Cycle(period, token)) => cycle_trip_fatal(period, &token),
    Some(Breach::Deadline) => fatal!(Timeout, Convert, "Conversion timed out!"),
    Some(Breach::ReadBudget) => read_budget_error(),
  }
}

/// The read [`read_budget`] refuses: an error for the run to end on, no Fatal (nothing logged, nothing latched).
#[cold]
#[inline(never)]
fn read_budget_error() -> Result<CheckedRead> {
  Err(Error::from(ErrorData {
    target:   ErrorTarget::Timeout,
    category: ErrorCategory::ReadBudget,
    message:  "A budgeted run read all it may".to_string(),
  }))
}

impl Gullet {
  /// Count reads from 0 again, the limits kept (a failed `reading_from_mouth`, a kept document's spent token limit,
  /// [`renew_spent_token_budget`]); what a budgeted run has left stays what it has left ([`read_budget`]).
  fn restart_progress(&mut self) {
    let progress = self.progress;
    self.read_budget_at = self.read_budget_at.map(|at| at.saturating_sub(progress));
    self.progress = 0;
    self.full_read_at = 0;
  }

  /// The next value of `progress` at which a read has anything to do but pop a token: [`next_due_read`], or 0 under
  /// `LATEXML_DEBUG_FATAL`, whose ring records every token.
  fn next_full_read(&self) -> u64 {
    if *DEBUG_FATAL {
      return 0;
    }
    let due = next_due_read(self.progress, self.token_limit, self.cycle_guard_activate);
    // (and the read past a budget, and each one after it: [`read_budget`])
    self.read_budget_at.map_or(due, |at| {
      due.min(at.saturating_add(1).max(self.progress.saturating_add(1)))
    })
  }
}

/// The first count past `read` at which [`read_internal_token_full`]'s tests have something to do, by the count alone:
/// past the token `limit`, a multiple of the deadline's period, or in one of the cycle guard's windows, phases
/// 1..=`CYCLE_GUARD_DUTY_ON` of a period past its `floor`.
fn next_due_read(read: u64, limit: Option<u64>, floor: u64) -> u64 {
  let deadline = (read | DEADLINE_CHECK_MASK) + 1;
  let limit = limit.map_or(u64::MAX, |limit| limit.saturating_add(1));
  let guard = match read.checked_sub(floor) {
    None => floor + 1,
    Some(past) => {
      let phase = past & (CYCLE_GUARD_DUTY_PERIOD - 1);
      if phase < CYCLE_GUARD_DUTY_ON {
        read + 1
      } else {
        read + (CYCLE_GUARD_DUTY_PERIOD - phase) + 1
      }
    },
  };
  deadline.min(limit).min(guard)
}

const DEADLINE_CHECK_MASK: u64 = (1 << 16) - 1;

/// TeX's limit on simultaneously open input files (`\input` files and `\scantokens` pseudo-files): `max_in_open`,
/// texmf.cnf:868 (TL 2025; tex.web §328 `begin_file_reading` checks `in_open = max_in_open` before opening another).
pub const MAX_IN_OPEN: usize = 15;

/// Token-limit breach ([`read_internal_token_checked`]). The cycle guard
/// already dumps its window when it trips, but a runaway that reaches THIS
/// limit is by definition one the cycle guard did NOT recognise — an aperiodic
/// grind (a counter that keeps advancing, a list that keeps growing). Those
/// are exactly the ones with no other clue in the log, so dump the same
/// recent-token ring here. Without it a TokenLimit fatal says only "infinite
/// loop?" and every investigation starts from zero (witness 2606.21610, a
/// 42 s silent grind).
#[cold]
#[inline(never)]
fn token_limit_fatal(limit: u64) -> Result<CheckedRead> {
  let msg = s!("Token limit of {} exceeded, infinite loop?", limit);
  if *DEBUG_FATAL {
    eprintln!("[debug-fatal] token limit tripped: {msg}");
    DEBUG_RECENT_TOKENS.with(|ring| {
      let ring = ring.borrow();
      let recent: Vec<&str> = ring.iter().map(String::as_str).collect();
      eprintln!(
        "[debug-fatal] last {} read tokens: {}",
        ring.len(),
        recent.join(" ")
      );
    });
  }
  Fatal!(Timeout, TokenLimit, msg);
}

/// Pushback-limit breach ([`read_internal_token_checked`]). Diagnostic: the
/// looping token window is right here in the pushback — dump its head so the
/// cycle is identifiable from logs.
#[cold]
#[inline(never)]
fn pushback_limit_fatal(limit: usize) -> Result<CheckedRead> {
  if *DEBUG_FATAL && let Some(rt) = gullet!().runtime.as_ref() {
    let head: Vec<String> = rt
      .pushback
      .iter()
      .take(48)
      .map(|t| format!("{t:?}"))
      .collect();
    // (on a line of its own: the progress line it follows is not ended)
    eprintln!("\n[debug-fatal] pushback head: {}", head.join(" "));
  }
  let msg = s!(
    "Pushback limit of {} exceeded, infinite loop?{}",
    limit,
    location_line()
  );
  Fatal!(Timeout, PushbackLimit, msg);
}

/// Cycle-guard trip ([`read_internal_token_checked`]): a small-period infinite
/// expansion loop, cut with a clean Fatal in O(window) extra tokens instead of
/// grinding to the token limit (and the gigabytes of RSS that implies).
#[cold]
#[inline(never)]
fn cycle_trip_fatal(period: usize, nextt: &Token) -> Result<CheckedRead> {
  let msg = s!(
    "Infinite expansion loop: a window of {} token(s) repeated {}+ times",
    period,
    crate::cycle_guard::REPEAT
  );
  if *DEBUG_FATAL {
    eprintln!("[debug-fatal] gullet cycle guard tripping on token {nextt:?}: {msg}");
    {
      let g = gullet_root().borrow();
      eprintln!(
        "[debug-fatal] pushback backlog samples (oldest first): {:?}; pushback now {}",
        g.cycle_guard.backlog_trace(),
        g.runtime.as_ref().map_or(0, |rt| rt.pushback.len())
      );
    }
    DEBUG_RECENT_TOKENS.with(|ring| {
      let ring = ring.borrow();
      let recent: Vec<&str> = ring.iter().map(String::as_str).collect();
      eprintln!("[debug-fatal] last 512 read tokens: {}", recent.join(" "));
    });
  }
  Fatal!(Timeout, Recursion, msg);
}

/// Read a token as tex.web §367 `\noexpand` does: `get_token` under
/// `scanner_status := normal`, so an input level that ends here closes
/// without a runaway (§362 `end_file_reading`, §336 passes) and the read goes
/// on in the enclosing level. Crosses exactly what `read_x_token` drains:
/// autoclose mouths with a parent (`\input` files, `\scantokens`
/// pseudo-files, line remainders), never a `reading_from_mouth` context. A
/// definition, text, preamble or macro argument that runs off a file's end is
/// still a §338 runaway: [`read_token`] stops there, and the scan recovers by
/// its [`ScannerStatus`] ([`recover_at_file_end`]).
/// This is what `\everyeof{\noexpand}` relies on
/// (catchfile.sty:251-261, morewrites.sty:465, l3build regression-test.tex:101).
/// Guards: `noexpand_input_ends::*`.
pub fn read_token_across_input_ends() -> Result<Option<Token>> {
  loop {
    if let Some(token) = read_token()? {
      return Ok(Some(token));
    }
    let crossable = {
      let gullet = gullet!();
      gullet.runtime.as_ref().is_some_and(|r| r.autoclose) && !gullet.mouthstack.is_empty()
    };
    if !crossable {
      return Ok(None);
    }
    close_mouth(false)?;
  }
}

/// Read a token as a primitive reads one: tex.web §365 `get_token` under the
/// current [`ScannerStatus`] (`\let`, `\futurelet`, `\afterassignment`,
/// `\aftergroup`, `\expandafter`, a `Token` parameter). An input level
/// that ends here closes (§362 `end_file_reading`) and §336
/// `check_outer_validity` looks at the status:
/// - `normal`: no runaway; the read goes on in the enclosing input, as
///   [`read_token_across_input_ends`] reads, so a primitive that is the last
///   token of an `\input` file takes its token from the input that follows;
/// - `defining`, `absorbing`, `aligning`: the scan in progress ran off the file,
///   and the primitive's read meets it: the runaway is reported there and
///   TeX's recovery tokens are read ([`recover_at_file_end`]), so an
///   `\edef\x{\expandafter` at a file's end reads the inserted `}` and
///   `\x` is empty, as in pdflatex;
/// - `matching`: TeX reads a macro's arguments without expanding, so it gives
///   no primitive's read this status, but Rust does: an expandable primitive
///   with typed parameters (`\csname CSName`, `\number Number`, `\readline …
///   Token`) reads them at `matching`, set by `Expandable::read_call_arguments`.
///   The read stops at the file's end (a residual: `\csname a\expandafter` as
///   a file's last tokens does not cross), and so does a macro's `Token`
///   argument (the macro gets `\relax`, the `Token` parameter's end value).
///
/// `\ifx` and `\ifdefined` read at `normal` whatever the status (§507), with
/// [`read_token_across_input_ends`]. The status is consulted only once the
/// current input has run out.
///
/// Guards: `token_kernel_gaps::*`.
pub fn read_primitive_token() -> Result<Option<Token>> {
  if let Some(token) = read_token()? {
    return Ok(Some(token));
  }
  match scanner_status() {
    ScannerStatus::Normal => read_token_across_input_ends(),
    ScannerStatus::Matching => Ok(None),
    _ => loop {
      if let Some(token) = read_token()? {
        return Ok(Some(token));
      }
      if recover_at_file_end()? != FileEndRecovery::Inserted {
        return Ok(None);
      }
    },
  }
}

/// [`read_primitive_token`] for `\aftergroup`, which saves a column end (`&`, `\cr`) as any token: the cell then ends
/// after the group. Read as elsewhere, the `&` ends the cell inside its group: phystex.sty:99 `\def\wick@and{\aftergroup&}`
/// (hep-ph0608213) looped, and TL 2025 stops with "interwoven alignment preambles" (tex.web §1131; OD #1518).
pub fn read_token_or_column_end() -> Result<Option<Token>> {
  if has_reading_alignment() && align_group_count() == 0 {
    match read_internal_token_checked(CommentSink::Pending)? {
      CheckedRead::Tok(token) if is_column_end(&token).is_some() => return Ok(Some(token)),
      first => {
        if let Some(token) = read_token_after(first)? {
          return Ok(Some(token));
        }
      },
    }
  }
  read_primitive_token()
}

/// The control sequence a definition names: tex.web §1215 `get_r_token`,
/// `repeat get_token until cur_tok<>space_token` (`\def`, `\let`, `\futurelet`,
/// `\chardef`, `\countdef` …). Each read is [`read_primitive_token`], so a
/// bare `\let` or `\def` as a file's last token takes its name from the input
/// after the file, skipping the spaces there.
///
/// A name that is neither a control sequence nor an active character
/// (`cur_cs=0`) is "Missing control sequence inserted": the token is read
/// again (`back_input`) and the frozen `\inaccessible` (§222
/// `frozen_protection`) is named instead, so `\gdef{}X{Y}` defines it and
/// typesets `X{Y}`. yquant-doc.tex:3832's `\gdef{…` (an `\edef`-expanded
/// `\pgfsyssoftpath@flushbuffers`) had installed a macro on the Begin catcode,
/// and every later `{` read a delimited argument: 1001 errors and a Fatal.
/// Perl reads the name as a `Token` (TeX_Macro.pool.ltxml:174-177) and shares
/// that. A frozen control sequence as the name (`cur_cs>frozen_control_sequence`,
/// dropped with the same error) is not modelled: Rust has none.
///
/// A `\noexpand`ed name is the control sequence it marks: §358 `get_next`
/// sets `cur_cs` to the shadowed token, so `\expandafter\def\noexpand\foo`
/// defines `\foo`. Rust's marker is a `\special_relax` family token, which
/// had defined the family's shared `\relax` meaning instead.
///
/// Guards: `rtoken_patchcmd::def_of_a_non_cs_defines_inaccessible`,
/// `rtoken_patchcmd::let_family_of_a_non_cs_reads_the_token_again`,
/// `rtoken_patchcmd::noexpand_marked_name_is_its_control_sequence`.
pub fn read_redefinable_token() -> Result<Option<Token>> {
  loop {
    match read_primitive_token()? {
      Some(token) if token.get_catcode() == Catcode::SPACE => {},
      Some(token) if token.is_noexpand_family() => {
        return Ok(Some(token.noexpand_shadowed().unwrap_or(token)));
      },
      Some(token) if !token.get_catcode().is_active_or_cs() => {
        Error!(
          "expected",
          "<cs>",
          "Missing control sequence inserted",
          s!("{} cannot be a definition's name", token.stringify()),
          "Please don't say `\\def cs{...}', say `\\def\\cs{...}'.\n\tI've inserted an \
           inaccessible control sequence so that your definition will be completed without \
           mixing me up too badly."
        );
        unread_one(token);
        // `\inaccessible ` is how TeX prints it (§262 `print_cs`); the
        // trailing space keeps it apart from a document's `\inaccessible`
        // (not from `\csname inaccessible\space\endcsname`, nor from a
        // `\DeclareRobustCommand\inaccessible`'s inner macro).
        return Ok(Some(T_CS!("\\inaccessible ")));
      },
      other => return Ok(other),
    }
  }
}

/// Read a token that the calling macro/primitive REQUIRES, holding the
/// "argument expected but input ended" diagnostic in one place.
///
/// `read_token()` returning `None` (input exhausted) is a normal, expected
/// control-flow signal in most contexts (end of file/group/optional-arg scan) —
/// so the primitive deliberately keeps the `Option`. But for a caller that
/// genuinely requires a token here, `None` is TeX's *"File ended while scanning
/// use of \cs"* error state (real `pdftex` raises an `! Emergency stop`). This
/// helper emits that parity `Error!` once, centrally, instead of every call site
/// `.unwrap()`-panicking on the `None`. It STILL returns the `Option` (it does
/// NOT fabricate a token), so the type system keeps each caller honest about how
/// it degrades — close its group, substitute a default, etc.
pub fn read_token_required(what: &str) -> Result<Option<Token>> {
  let tok = read_token()?;
  if tok.is_none() {
    Error!(
      "expected",
      what,
      format!("input ended while scanning use of {what}")
    );
  }
  Ok(tok)
}

/// Gullet.pm `readToken` (L300-324); its loop is in `read_token_after`.
pub fn read_token() -> Result<Option<Token>> {
  let first = read_internal_token_checked(CommentSink::Pending)?;
  // The usual token: no alignment is being read, so it ends no column, and it is no `\dont_expand`.
  if let CheckedRead::Tok(token) = first
    && !has_reading_alignment()
    && !(token.code == Catcode::CS && token.text == pin!("\\dont_expand"))
  {
    match token.get_catcode() {
      Catcode::BEGIN => increment_align_group_count(),
      Catcode::END => decrement_align_group_count(),
      _ => {},
    }
    return Ok(Some(token));
  }
  read_token_after(first)
}

/// [`read_token`] given what its first read found, in full: the alignment and `\dont_expand` cases.
#[inline(never)]
fn read_token_after(first: CheckedRead) -> Result<Option<Token>> {
  let mut next_token: Option<Token>;
  let mut read = Some(first);
  loop {
    // Combined checkpoint + raw read + cycle fingerprint, one borrow.
    let this_read = match read.take() {
      Some(this_read) => this_read,
      None => read_internal_token_checked(CommentSink::Pending)?,
    };
    next_token = match this_read {
      CheckedRead::NoRuntime => return Ok(None),
      // A marked eTeX pseudo-file (`\scantokens`) end is NOT crossed here:
      // its `\everyeof` payload was already read at the file's own level
      // (`read_internal_token_checked`, `eof_seen`), so this is the true end
      // — a delimited scan whose marker misses must not escape into the
      // enclosing LIVE stream (inside an alignment cell it swallowed the
      // column-after program as data and poisoned l3tl rescan results: l3doc
      // `\tl_replace_all` 5-token loop, witnesses spath3/litetable-zh/
      // zref-check; settled dead-end, tried 3× 2026-09-01). Plain execution
      // crosses via read_x_token's autoclose drain.
      CheckedRead::Exhausted => None,
      CheckedRead::Tok(t) => Some(t),
    };
    // ProgressStep() if ($$self{progress}++ % $TOKEN_PROGRESS_QUANTUM) == 0;

    // Strict-Perl translation of Gullet.pm `readToken`:
    //   alignment column-end check → \dont_expand check → break
    //   ALIGN_STATE tracking happens AFTER the loop, on the FINAL
    //   token to be returned (Perl L320-324).
    if let Some(ref nextt) = next_token {
      if (align_group_count() == 0)
        && has_reading_alignment()
        && let Some((_atoken, atype, ahidden)) = is_column_end(nextt)
      {
        let reading_alignment = get_reading_alignment().unwrap();
        if let DigestedData::Alignment(data) = reading_alignment.data() {
          // The token as read goes back after the v-part, not its canonical `\cr`/`&` (Perl Gullet.pm:310 passes
          // `$token`): TeX drops the token and keeps its meaning (tex.web §789), so a `\let\crnorm=\cr` is no name a
          // v-part's keyword scan can expand — with `\cr` itself redefined (`\def\cr{&\crnorm}`, Cowan's tables.tex)
          // a `\vrule` before it read the macro's `&` (hep-ph9612244, hep-ph9711334). Guard
          // `perfect_kernel_batch68z::a_let_cr_ends_the_row_as_itself`.
          handle_template(data.borrow_mut(), *nextt, atype, ahidden)?;
        } else {
          return Err("reading_alignment should always contain DigestedData::Alignment".into());
        }
        continue; // Perl: handleTemplate then continue while(1) loop
      }
      if nextt.code == Catcode::CS && nextt.text == pin!("\\dont_expand") {
        // `\noexpand <tok>`: collapse to the per-token `\special_relax` family,
        // encoding <tok>'s identity in the name (faithful to TeX's
        // `no_expand_flag`, which keeps `cur_cs`). End-of-input ⇒ bare
        // `\special_relax` (nothing to shadow).
        next_token = Some(match read_token()? {
          Some(tok) => crate::token::noexpand_family(&tok),
          None => T_CS!("\\special_relax"),
        });
      }
      break;
    } else {
      break;
    }
  }
  // Perl Gullet.pm L320-324: ALIGN_STATE tracking happens AFTER the loop,
  // applied only to the FINAL returned token. Previously this was inside
  // the loop BEFORE the alignment check, which prevented column-end
  // template handling on `{` tokens (count became 1 before the check).
  if let Some(ref nextt) = next_token {
    match nextt.get_catcode() {
      Catcode::BEGIN => increment_align_group_count(),
      Catcode::END => decrement_align_group_count(),
      _ => {},
    }
  }
  Ok(next_token)
}

/// Engage the expansion-stream cycle guard only after this many tokens — above
/// the ordinary range (measured known-good papers 0.6–7.5M under the 2026-06-10
/// all-three-loop accounting; 20M keeps them fingerprint-free with ~2.7×
/// headroom), so only a runaway (heading for the 20G `token_limit` / RSS cap)
/// records fingerprints, cut off in O(window) tokens (false positives guarded by
/// the period-`REPEAT` requirement, not this bound). DEFAULT floor; graphics-heavy
/// packages legitimately reach ~100–155M (math0402448 xy-pic, 1805.03265 tikz-cd)
/// and raise it to [`CYCLE_GUARD_ACTIVATE_GRAPHICS`] at load via
/// [`raise_cycle_guard_activate`], the 20G `token_limit` staying the backstop.
const CYCLE_GUARD_ACTIVATE: u64 = 20_000_000;

/// Cycle-guard activation floor for graphics-heavy bindings (pgf/tikz/xy).
/// These packages legitimately expand 100M+ tokens; this floor sits above the
/// heaviest measured healthy graphics doc (1805.03265 tikz-cd ~155M) so they
/// stay out of the per-token fingerprint regime, while remaining far below the
/// 20G `token_limit` backstop. Raised — never lowered — per [`raise_cycle_guard_activate`].
pub const CYCLE_GUARD_ACTIVATE_GRAPHICS: u64 = 150_000_000;

/// Raise the cycle-guard activation floor for the current (thread-local) gullet,
/// only ever upward. Called from graphics package bindings (pgf/tikz/xy) whose
/// healthy expansion runs to 100M+ tokens — see [`CYCLE_GUARD_ACTIVATE_GRAPHICS`].
/// Idempotent and order-independent: loading several graphics packages just
/// re-asserts the same floor. The per-conversion reset (`initialize_gullet`)
/// restores the default so the raise does not leak across documents.
pub fn raise_cycle_guard_activate(floor: u64) {
  let mut g = gullet_mut!();
  if floor > g.cycle_guard_activate {
    g.cycle_guard_activate = floor;
    g.full_read_at = 0;
    // The duty-window phase is derived from `progress - cycle_guard_activate`
    // (see `read_internal_token_checked`); raising the floor while the guard
    // is already active shifts that phase, which could splice a previous
    // ON-window's ring history against a later window with no reset at the
    // seam. The history only ever describes the pre-raise regime — drop it.
    g.cycle_guard.reset();
  }
}

// Cluster F: bound gullet expansion-recursion depth (= `read_x_token`
// re-entrancy) so a runaway — an xint number-arg chain, a self-referential
// `\csname`/`\number`/`\romannumeral` — raises a fast `Fatal:Timeout:Recursion`
// rather than grinding to the watchdog / RSS fuse. Legit docs nest ≲20; the cap
// is 12_000. Env override `LATEXML_EXPAND_DEPTH_LIMIT` (0 disables).
thread_local! {
  static EXPAND_DEPTH: Cell<usize> = const { Cell::new(0) };
}
thread_local! {
  static EXPAND_DEPTH_LIMIT: Cell<usize> = const { Cell::new(12_000) };
}

/// Reset the counter + re-read the env limit each conversion (the thread-local
/// engine is reused; a caught unwind could otherwise leave the counter high).
fn reset_expand_depth() {
  EXPAND_DEPTH.set(0);
  EXPAND_DEPTH_LIMIT.set(
    std::env::var("LATEXML_EXPAND_DEPTH_LIMIT")
      .ok()
      .and_then(|v| v.trim().parse().ok())
      .unwrap_or(12_000),
  );
}

/// RAII depth counter for `read_x_token`: `enter` increments (Fatals past the
/// limit), drop decrements — so every return path stays balanced.
struct ExpandDepthGuard;
impl ExpandDepthGuard {
  #[inline]
  fn enter() -> Result<ExpandDepthGuard> {
    let d = EXPAND_DEPTH.get() + 1;
    EXPAND_DEPTH.set(d);
    let limit = EXPAND_DEPTH_LIMIT.get();
    if limit != 0 && d > limit {
      return Self::too_deep(d, limit);
    }
    Ok(ExpandDepthGuard)
  }

  /// The Fatal of [`Self::enter`], out of line: its message formatting kept `enter` itself from being
  /// inlined into every `read_x_token` (a 152-byte frame per read).
  #[cold]
  #[inline(never)]
  fn too_deep(d: usize, limit: usize) -> Result<ExpandDepthGuard> {
    EXPAND_DEPTH.set(d - 1); // Drop won't run — decrement here.
    Fatal!(
      Timeout,
      Recursion,
      format!("Excessive expansion recursion (depth {d} > {limit}); infinite macro loop?")
    );
  }
}
impl Drop for ExpandDepthGuard {
  #[inline]
  fn drop(&mut self) { EXPAND_DEPTH.set(EXPAND_DEPTH.get().saturating_sub(1)); }
}

/// Real LaTeX defines every optional-argument `\newcommand` through
/// `\@protected@testopt`: under a non-typesetting `\protect` regime
/// (`\protected@edef`/`\protected@write`) the command emits
/// `\protect\cs` UNEXPANDED. Our binding-level `\newcommand` builds a
/// bare `Optional` parameter with no such indirection, so a recursive
/// optional-arg macro (titlecaps' `\textnc` → `\titlecap[s]{…}` chain)
/// expanded forever under `\protected@edef` — 2 GB pushback OOM
/// (perfect-kernel sweep 16; real LaTeX and Perl-with-real-latex.ltx are
/// clean). Treat a leading-Optional definition as protected exactly when
/// `\protect` is not `\@typeset@protect` — literally
/// `\@protected@testopt`'s test. Cheap: the parameter check is a slice
/// peek; the state lookups run only for leading-Optional definitions
/// under partial expansion. A first parameter flagged
/// [`Parameter::testopt`](crate::parameter::Parameter::testopt) is a protected command
/// too: xargs's `\newcommandx` with any optional argument
/// (`\@protected@testopt@xargs`, xargs.sty:20-25, 205-212), whose first
/// argument may be a plain one.
fn optional_arg_protected(defn: &std::rc::Rc<dyn Definition>) -> bool {
  match defn.get_parameters() {
    Some(params) => match params.get_parameters().first() {
      Some(p) => {
        (p.name == crate::pin!("Optional") || p.testopt)
          && !super::definition::expandable::protect_is_typeset()
      },
      None => false,
    },
    None => false,
  }
}

/// TeX's number scan stops at the unexpandable head of a peeking macro.
/// latex.ltx's `\@ifnextchar` (1756-1760), and with it `\@ifstar`,
/// `\@testopt` and every `\newcommand` optional argument, opens with `\let`
/// and peeks by `\futurelet`; the digits of a number scan end at the first
/// unexpandable token (tex.web §445), so the peek happens only where the
/// macro is executed. Our peeking macros are closures that peek as they
/// expand: in a scan they stay unexpanded, the scan ends at them, and the
/// next reader outside the scan (the main loop) expands them; an alignment's
/// cell-head peek stops at them too ([`read_x_token_cell_head`]). Expanding them in the scan read the chosen branch
/// into the number (`\count@=1\@ifstar{7}{5}*` assigned 17), or its
/// conditionals into a false branch's skip: egpeirce.sty:184-189 `\ifodd
/// \the\value{cutdepth}%` + `\psset` → `\XKV@ifstar` exposed
/// `\let\ifXKV@st\iffalse` and the skip ran off the end of the document
/// (egpeirce-doc, 51 errors; Perl shares the bug). Guards:
/// `cluster_package_guards::ifnextchar_scans`.
#[inline]
pub fn scan_stops_at_futurelet_peek(defn: &std::rc::Rc<dyn Definition>) -> bool {
  in_number_scan() && defn.peeks_by_futurelet()
}

/// Whether `defn` expands when met by a reader that `fully_expand`s or not:
/// the gate `read_x_token` applies (protected macros, and binding-defined
/// optional-argument macros outside typesetting, wait unless fully
/// expanding; see [`optional_arg_protected`]; a number scan ends at a
/// peeking macro, [`scan_stops_at_futurelet_peek`]).
#[inline]
fn expands_now(defn: &std::rc::Rc<dyn Definition>, fully_expand: bool) -> bool {
  defn.is_expandable()
    && (fully_expand || (!defn.is_protected() && !optional_arg_protected(defn)))
    && !scan_stops_at_futurelet_peek(defn)
}

/// Does an `\if` open this protected macro, as TeX's `get_x_token` does (tex.web §506)? One of TeX's own text, yes. One of
/// LaTeXML's own stands for a command that is robust in LaTeX or begins with something unexpandable (`\href`, `\textcolor`:
/// color.sty:104 `\protect\leavevmode`), and its body doesn't say so: it stays closed, as does a command that waits in
/// `\@protected@testopt` ([`optional_arg_protected`]).
fn conditional_opens(defn: &std::rc::Rc<dyn Definition>) -> bool {
  use super::definition::origin::DefinitionOrigin::{Document, File, Format, LatexDump};
  defn.is_protected() && matches!(defn.get_origin(), LatexDump | Format | File | Document)
}

/// A place in the input ([`input_mark`]): how many mouths enclose it, the current mouth's read position, its
/// pushback's length then, the mark's serial on the mouth's watch (`PushbackWatch`), and the pushback's last
/// `MARK_HELD` tokens, the next to read last. `Copy`: a mark holds nothing on the heap, so the marks a ledger keeps (an
/// author block's each) cost what their number does, whatever the pushback holds (revRC1: a copy of the pushback per
/// mark made 3,000 macro-held authors take 3.7 GB).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputMark {
  depth:  usize,
  mouth:  (usize, usize, usize, usize),
  len:    usize,
  serial: u64,
  held:   [Option<Token>; MARK_HELD],
}

/// How many of the pushback's tokens an [`InputMark`] keeps: read below its length and put back, as many as these
/// leave the input unread (a peek, a `\futurelet`).
const MARK_HELD: usize = 4;

/// Whether `a` and `b` are the very same token: their text, catcode and provenance, field by field (`PartialEq` on
/// `Token` compares a meaning, not a token: any two spaces are equal, the provenance is not compared).
fn same_token(a: &Token, b: &Token) -> bool {
  #[cfg(feature = "token-locators")]
  if a.loc != b.loc {
    return false;
  }
  a.text == b.text && a.code == b.code && a.prov == b.prov
}

/// Is the next token read straight from the document's own text — nothing pushed back, the mouth a content file's
/// ([`Mouth::is_document_text`])? A macro called now reads its arguments from what the document wrote
/// (`state::note_document_call`).
pub fn reading_document_text() -> bool {
  gullet!()
    .runtime
    .as_ref()
    .is_some_and(|rt| rt.pushback.is_empty() && rt.mouth.is_document_text())
}

/// Mark the input as it stands: everything still to be read now ([`input_unread_since`]). What is pushed back after
/// the mark (a macro's expansion, unread on top of the pushback) is read before anything the mark holds.
pub fn input_mark() -> InputMark {
  let mut gullet = gullet_mut!();
  let depth = gullet.mouthstack.len();
  gullet.mark_serial += 1;
  let serial = gullet.mark_serial;
  let mut mark = InputMark {
    depth,
    mouth: (0, 0, 0, 0),
    len: 0,
    serial,
    held: [None; MARK_HELD],
  };
  if let Some(rt) = gullet.runtime.as_mut() {
    mark.len = rt.pushback.len();
    mark.mouth = rt.mouth.read_position();
    rt.watch.mark(serial, mark.len);
    let top = &rt.pushback[mark.len.saturating_sub(MARK_HELD)..];
    for (slot, token) in mark.held.iter_mut().zip(top) {
      *slot = Some(*token);
    }
  }
  mark
}

/// Whether none of the input `mark` held has been read since it was taken ([`input_mark`]): its mouth is still open,
/// has read no further, and its pushback still holds every token it held then (only what was pushed after the mark
/// was read, or what a mouth opened since holds). Read-only, for an observer telling apart what a call's expansion
/// did from what the input after the call did (the frontmatter observer's ledger, the title-page check's document
/// calls). The mouth's watch tells how short its pushback has been since the mark (`PushbackWatch`): no shorter
/// than the mark's length, nothing it held was read; shorter by at most `MARK_HELD` tokens, those read were put
/// back if the slots hold the very tokens they held (`same_token`: a peek leaves the input unread); shorter still,
/// it was read. Tokens read below the mark and others pushed in their place read as read, though the token now at
/// the mark's last slot equals the one it held — IEEEtran's `\IEEEauthorblockN{…}⏎\IEEEauthorblockA{…}`, whose
/// line-end space was read with `\IEEEauthorblockA` and its argument and whose expansion, longer, put another space
/// there: its affiliation calls read as the author block's own and were lost by the frontmatter emitter (2401.11731,
/// 1801.03314). No token is copied but the held ones: a mark costs at most one run of the watch, a test a binary
/// search of its runs.
pub fn input_unread_since(mark: &InputMark) -> bool {
  let gullet = gullet!();
  let depth = gullet.mouthstack.len();
  if depth < mark.depth {
    return false;
  }
  let runtime = if depth == mark.depth {
    gullet.runtime.as_ref()
  } else {
    gullet.mouthstack.get(depth - mark.depth - 1)
  };
  let Some(rt) = runtime else {
    return mark.len == 0 && mark.mouth == (0, 0, 0, 0);
  };
  if rt.mouth.read_position() != mark.mouth || rt.pushback.len() < mark.len {
    return false;
  }
  let Some(shortest) = rt.watch.shortest_since(mark.serial) else {
    return false;
  };
  let held_from = mark.len.saturating_sub(MARK_HELD);
  shortest >= mark.len
    || (shortest >= held_from
      && rt.pushback[shortest..mark.len]
        .iter()
        .zip(&mark.held[shortest - held_from..])
        .all(|(now, then)| then.is_some_and(|then| same_token(now, &then))))
}

/// What the invocation of a token with field provenance `prov` ([`Token::prov`]) consumed of its field's stored
/// value, now that it read what it reads: its own position up to the next token of that value still to be read, if
/// the pushback holds one (a primitive's or a macro's arguments: `\hspace{1em}`, `\\[2pt]`, `$x$`), else its own
/// position alone. The pushback only: a field's stored tokens are read from it (an expansion, a digested argument),
/// never from a mouth, so nothing is read or tokenized. OXIDIZED_DESIGN #715.
pub fn field_cover_of(prov: u16) -> crate::token::FieldCover {
  use crate::token::{field_prov_field, field_prov_pos};
  let (field, pos) = (field_prov_field(prov), field_prov_pos(prov));
  let next = {
    let gullet = gullet!();
    gullet
      .runtime
      .as_ref()
      .and_then(|rt| rt.pushback.last().map(|t| t.prov))
      .unwrap_or(0)
  };
  let end = if next != 0 && field_prov_field(next) == field && field_prov_pos(next) > pos {
    field_prov_pos(next)
  } else {
    pos + 1
  };
  crate::token::FieldCover { field, start: pos, end }
}

/// The expansion of a field token, its tokens about to go on the input: what it read is pending for the next box
/// ([`field_cover_of`]), and a rehearsal's notes hear of it (`token::FieldNotesHook`). Out of line: no token of a paper's
/// body is a field's.
#[cold]
#[inline(never)]
fn note_field_expansion(token: &Token, expansion: &Tokens) {
  let cover = field_cover_of(token.prov);
  crate::token::field_cover_set_pending(cover);
  if let Some(notes) = crate::token::field_notes_hook() {
    notes(
      token,
      cover,
      crate::token::FieldInvocation::Expanded(expansion),
    );
  }
}

/// A look at the input's pushback as it stands, the next token to read last; nothing is read, so nothing is tokenized
/// or counted. For a native reader of what a macro's own expansion put there ([`crate::definition::expandable::NativeCall`]).
pub fn with_pushback<R>(look: impl FnOnce(&[Token]) -> R) -> Option<R> {
  gullet!().runtime.as_ref().map(|rt| look(&rt.pushback))
}

/// Consume the pushback down to its first `len` tokens, as a native reader's answer does ([`with_pushback`]); braces
/// among them must balance, since the brace ledger counts none of them, read or not.
pub fn consume_pushback_to(len: usize) {
  if let Some(ref mut runtime) = gullet_mut!().runtime {
    runtime.pushback.truncate(len);
    runtime.watch.note_len(runtime.pushback.len());
  }
}

/// How many more levels of expansion recursion the guard of `read_x_token` allows, `usize::MAX` if it is off.
pub fn expand_depth_left() -> usize {
  match EXPAND_DEPTH_LIMIT.get() {
    0 => usize::MAX,
    limit => limit.saturating_sub(EXPAND_DEPTH.get()),
  }
}

/// Whether the input's pushback is empty: no token of a field's stored value is left to read ([`field_cover_of`]).
pub fn pushback_is_empty() -> bool {
  gullet!()
    .runtime
    .as_ref()
    .is_none_or(|rt| rt.pushback.is_empty())
}

/// How many tokens the input's pushback holds ([`with_pushback`]): a macro's expansion is being read while it holds more
/// than it did before the expansion (a rehearsal's notes, `token::FieldNotesHook`).
pub fn pushback_len() -> usize { gullet!().runtime.as_ref().map_or(0, |rt| rt.pushback.len()) }

/// Expand `token` (defined as `defn`) ONE level and push the expansion back
/// onto the input, as `read_x_token` does for each expandable token it meets.
#[inline]
fn invoke_expansion(token: Token, defn: &std::rc::Rc<dyn Definition>) -> Result<()> {
  // (Perl's `local $LaTeXML::CURRENT_TOKEN`, Gullet.pm:240: gone however the expansion ends, an `Err` too)
  let _token_guard = local_current_token_guard(token);
  // Grow the native stack ahead of deep expansion recursion (xint
  // `\XINT_…` number-arg chains nest tens of thousands deep) so
  // finite-deep recursion completes instead of overflowing the conversion
  // thread's 256 MB stack → SIGABRT (Perl degrades via `$MAXSTACK`). This
  // only grows the stack; the depth CAP is `ExpandDepthGuard` at the top
  // of `read_x_token` / `expand_once_partial`. Same idiom as the recursive walks in `document.rs`
  // / the math parser; params in `crate::stack_guard`.
  // The expansion goes straight onto the input (`Definition::invoke_onto_input`, tex.web §390) unless it is
  // inspected on the way: token-locators fill its origins, `TRACE_GROUP_END` counts its groups.
  // A token of a frontmatter field's stored value passes its provenance to its expansion (`Token::prov`).
  if cfg!(not(feature = "token-locators")) && !*TRACE_GROUP_END && token.prov == 0 {
    crate::stack_guard::maybe_grow(|| defn.invoke_onto_input(false))?;
    return Ok(());
  }
  let mut invoked = crate::stack_guard::maybe_grow(|| match defn.native_expansion()? {
    Some(expansion) => Ok(expansion),
    None => defn.invoke(false),
  })?;
  if token.prov != 0 {
    // the macro's position and its arguments are covered by the boxes its expansion digests to (or by the next ones,
    // when it expands to nothing): a field's print is whole with them (OXIDIZED_DESIGN #715)
    note_field_expansion(&token, &invoked);
    crate::token::inherit_field_prov(token.prov, &mut invoked);
  }
  // token-locators: fill-only origin inheritance. A macro that
  // expands into synthesized tokens with no origin — e.g.
  // `\today → ExplodeText!(Today!())` yielding "May 25, 2026" —
  // would leave its output unlocatable. Attribute such tokens to
  // the invocation site so the rendered text is source-mapped.
  // The inherited handle is flagged `inherited` (one push per
  // expansion, shared by every result token), so `child_span`'s
  // genuine-origin-first scan never lets a macro's structural body
  // literals widen its arguments' content-exact span. We also never
  // overwrite a token that already carries an origin. See
  // SOURCE_PROVENANCE.md §3.1.3.
  #[cfg(feature = "token-locators")]
  {
    let inv_loc = token.loc;
    if inv_loc != 0 {
      let mut inherited = 0u32;
      for t in invoked.unlist_mut() {
        if t.loc == 0 {
          if inherited == 0 {
            inherited = crate::token::push_inherited_origin(inv_loc);
          }
          t.loc = inherited;
        }
      }
    }
  }
  if *TRACE_GROUP_END {
    // Print per-event {macro, delta} so post-processing can sum
    // by-macro to find which expandable CS contributes net +/- 1
    // imbalance across the run. Format: TRACE_GE delta CS
    let (mut begs, mut ends) = (0, 0);
    for t in invoked.unlist_ref() {
      if *t == T_CS!("\\group_begin:") || *t == T_CS!("\\begingroup") {
        begs += 1;
      } else if *t == T_CS!("\\group_end:") || *t == T_CS!("\\endgroup") {
        ends += 1;
      }
    }
    if begs > 0 || ends > 0 {
      eprintln!(
        "TRACE_GE delta={} begs={} ends={} cs={}",
        begs - ends,
        begs,
        ends,
        token
      );
    }
  }
  unread_expansion(invoked);
  Ok(())
}

/// Expand `token`, just read, ONE level if `read_x_token(Some(false), ..)`
/// would expand it, pushing the expansion back onto the input, and report
/// whether it did. A reader that must look at every token an expansion yields
/// before expanding it further (the case changer's l3text checks) steps with
/// this; a token it leaves alone is still the caller's to handle (unread it
/// for `read_x_token` to return, stub or resolve). A protected macro stays closed, as in an `\edef` and at a cell's head
/// (pdftex.web `get_x_or_protected`); a reader of ours that opens a command to see its text takes [`expand_once`].
pub fn expand_once_partial(token: Token) -> Result<bool> { expand_one_level(token, false) }

/// TeX's `expand` (tex.web §366), what `\expandafter` does: `token` expanded ONE level, be it protected or not.
pub fn expand_once(token: Token) -> Result<bool> { expand_one_level(token, true) }

fn expand_one_level(token: Token, fully_expand: bool) -> Result<bool> {
  let _depth_guard = ExpandDepthGuard::enter()?;
  let defn = with_meaning(&token, |defn_opt| match defn_opt {
    Some(Stored::Token(_)) | Some(Stored::None) | None => None,
    Some(other) => other.to_definition(),
  });
  // (a reported undefined `\ifX` expands as the `\iffalse` it reads as)
  let defn =
    defn.or_else(|| conditional_of(&token).map(|defn| defn as std::rc::Rc<dyn Definition>));
  match defn {
    Some(defn) if expands_now(&defn, fully_expand) => {
      invoke_expansion(token, &defn)?;
      Ok(true)
    },
    _ => Ok(false),
  }
}

/// The alignment's cell-head peek (tex.web §785 `align_peek`, §791, §342): expand to the first unexpandable or protected
/// token, and stop, unexpanded, at a definition that peeks by `\futurelet` ([`Definition::peeks_by_futurelet`]), as
/// TeX stops at `\@ifnextchar`'s `\let` (latex.ltx:1756-1761; OD 1627; 2608.11927, diagbox.sty:212, 2406.11917).
pub fn read_x_token_cell_head() -> Result<Option<Token>> {
  read_x_token_cell_head_stopping_at(|_| false)
}

/// [`read_x_token_cell_head`], also stopping, unexpanded, at a token `stop` accepts (empheq's `left`, which looks for
/// a `\multicolumn` before it expands).
pub fn read_x_token_cell_head_stopping_at(stop: impl Fn(&Token) -> bool) -> Result<Option<Token>> {
  loop {
    let Some(token) = read_token()? else {
      return read_x_token(Some(true), false, Some(false));
    };
    if stop(&token) {
      return Ok(Some(token));
    }
    if token.get_catcode().is_active_or_cs()
      && with_meaning(&token, |defn| {
        defn
          .and_then(Stored::to_definition)
          .is_some_and(|defn| defn.is_expandable() && defn.peeks_by_futurelet())
      })
    {
      return Ok(Some(token));
    }
    if !expand_once_partial(token)? {
      unread_one(token);
      return read_x_token(Some(true), false, Some(false));
    }
  }
}

/// Read the next non-expandable token, expanding until one appears. Hot path —
/// `read_token` is folded in. `toplevel` (default true): on mouth exhaustion,
/// step to the containing mouth. `fully_expand` (default = toplevel): expand
/// even protected defns ("for execution"). Unlike `read_balanced`, does NOT
/// defer `\the` & friends; `\noexpand`'d tokens act like `\relax`. For `\if`/
/// `\ifx` arguments pass `for_conditional=true` (handles `\noexpand` and CS
/// `\let` to tokens specially), and `fully_expand` for `\if` and `\ifcat` (`conditional_opens`).
pub fn read_x_token(
  toplevel_opt: Option<bool>,
  for_conditional: bool,
  fully_expand_opt: Option<bool>,
) -> Result<Option<Token>> {
  // toplevel should be true by default
  let toplevel = toplevel_opt.unwrap_or(true);
  let fully_expand = fully_expand_opt.unwrap_or(toplevel);
  let _depth_guard = ExpandDepthGuard::enter()?; // Cluster F expansion-depth cap
  loop {
    // Combined checkpoint + raw read: this loop reads via the low-level
    // `read_internal_token_checked` (NOT `read_token`), so it runs the same
    // guards itself — otherwise every full-expansion read path (`\edef`,
    // `read_balanced`, csname construction) bypasses the token/pushback
    // limits and the expansion cycle guard entirely, and a `\def\x{a\x}`
    // runaway grinds to the multi-GB watchdog instead of a clean Fatal.
    let next_token = match read_internal_token_checked(CommentSink::Pending)? {
      // No runtime ≡ nothing more to read. (The pre-merge code fell through
      // to the exhausted branch below, whose autoclose peek — runtime gone ⇒
      // not autoclose — concluded Ok(None); return that directly.)
      CheckedRead::NoRuntime => return Ok(None),
      CheckedRead::Exhausted => None,
      CheckedRead::Tok(t) => Some(t),
    };
    //ProgressStep() if ($$self{progress}++ % $TOKEN_PROGRESS_QUANTUM) == 0;
    let Some(token) = next_token else {
      if read_x_token_crosses_input_end()? {
        continue;
      }
      return Ok(None);
    };
    if token.get_catcode() == Catcode::CS && token.text == pin!("\\dont_expand") {
      return read_x_token_dont_expand(for_conditional);
    }
    // Wow!!!!! See TeX the Program \S 309
    // SHOULD count nesting of { }!!! when SCANNED (not digested)
    if has_reading_alignment() {
      match read_x_token_column_end(token)? {
        ColumnEndRead::Worked => continue,
        ColumnEndRead::EndsNumberScan => return Ok(Some(token)),
        ColumnEndRead::NotOne => {},
      }
    }
    if token.get_catcode().is_active_or_cs() {
      if let Some(character) = shorthand_in_a_key(&token) {
        return Ok(Some(character));
      }
      // Read the meaning via closure so we can branch on the borrowed
      // Stored without cloning (Stored::clone was ~1% of total on
      // siunitx-heavy profiles; this site fires on every CS/ACTIVE
      // expansion — the hottest lookup_meaning caller).
      enum Outcome {
        LetTo(Token),
        Undefined,
        NonExpandable,
        Closed,
        Invoke(std::rc::Rc<dyn Definition>),
      }
      let outcome = with_meaning(&token, |defn_opt| match defn_opt {
        Some(Stored::Token(t)) => Outcome::LetTo(*t),
        Some(Stored::None) | None => Outcome::Undefined,
        Some(other) => match other.to_definition() {
          Some(defn) => {
            if expands_now(
              &defn,
              fully_expand && (!for_conditional || conditional_opens(&defn)),
            ) {
              Outcome::Invoke(defn)
            } else if for_conditional && fully_expand && defn.is_expandable() {
              Outcome::Closed
            } else {
              Outcome::NonExpandable
            }
          },
          None => Outcome::Undefined,
        },
      });
      match outcome {
        Outcome::LetTo(let_token) => {
          return Ok(Some(if for_conditional { let_token } else { token }));
        },
        Outcome::Undefined => match read_x_token_undefined(token)? {
          Some(result) => return Ok(Some(result)),
          None => continue,
        },
        Outcome::NonExpandable => {
          return Ok(Some(token));
        },
        // (the test reads a robust command's `\protect`, and the command is left to run: [`conditional_opens`])
        Outcome::Closed => {
          unread_one(token);
          let protect = T_CS!("\\relax");
          return Ok(Some(protect));
        },
        Outcome::Invoke(defn) => {
          if READING_OPERAND.get()
            && let Some(value) = operand_value(&token, &*defn)
          {
            unread(value);
            continue;
          }
          invoke_expansion(token, &defn)?;
          continue;
        },
      }
    } else {
      // Perl Gullet.pm L421-422: track { and } at scan level for ALIGN_STATE
      match token.get_catcode() {
        Catcode::BEGIN => increment_align_group_count(),
        Catcode::END => decrement_align_group_count(),
        _ => {},
      }
      return Ok(Some(token));
    }
  }
}

/// [`read_x_token`] at the end of its input: whether a transparent injection closed and reading goes on.
#[cold]
#[inline(never)]
fn read_x_token_crosses_input_end() -> Result<bool> {
  {
    let gullet = gullet!();
    let current_is_autoclose = gullet
      .runtime
      .as_ref()
      .map(|r| r.autoclose)
      .unwrap_or(false);
    // Drain a *transparent autoclose injection* (\scantokens, raw_tex) and
    // resume the enclosing mouth even for a BOUNDED reader (toplevel==false,
    // e.g. the InputDefinitions file loop) — these are part of the current
    // logical stream. Faithful to tex.web `get_next` §362-365 (exhausting any
    // input level resumes the enclosing one; \scantokens is a pseudo-file
    // level). DIVERGES from Perl `Gullet.pm` readXToken, which gates on
    // `autoclose = toplevel` and so returns at the first exhausted mouth —
    // truncating a `.sty` whenever `\scantokens` runs mid-load (witness
    // 1906.03240: real babel.sty `\selectlanguage` dropped every later def →
    // undefined-CS cascade; Perl's hand-written babel.ltxml dodges it).
    // A non-autoclose boundary is left to its owner (return None).
    if !current_is_autoclose || gullet.mouthstack.is_empty() {
      return Ok(false);
    }
  }
  close_mouth(false)?; // Drain the autoclose injection; resume the parent.
  Ok(true)
}

/// [`read_x_token`] of `\dont_expand`.
#[cold]
#[inline(never)]
fn read_x_token_dont_expand(for_conditional: bool) -> Result<Option<Token>> {
  let unexpanded = match read_token()? {
    Some(t) => t,
    None => return Ok(Some(T_CS!("\\special_relax"))), // \dont_expand at end-of-input
  };
  if for_conditional && unexpanded.code == Catcode::ACTIVE {
    Ok(Some(unexpanded))
  } else {
    // `\noexpand <tok>`: per-token `\special_relax` family encoding <tok>'s
    // identity in the name — faithful to TeX's `no_expand_flag`, which keeps
    // `cur_cs` while giving relax meaning for this one access. (Perl
    // readXToken returns a bare `\special_relax`, dropping the identity;
    // recovering it is a deliberate, SURPASS-PERL fidelity fix so a
    // `\noexpand`'d delimiter — e.g. xint's `\XINTfstop`, witness
    // 1804.01117 — reaches the surrounding parser as itself. The marker
    // lasts for this one read: a scanner that puts the token back puts
    // back its plain self (`unread_scanned`, KNOWN_PERL_ERRORS #255).)
    Ok(Some(crate::token::noexpand_family(&unexpanded)))
  }
}

/// What [`read_x_token`] does with a token while an alignment is being read.
enum ColumnEndRead {
  Worked,
  EndsNumberScan,
  NotOne,
}

/// [`read_x_token`] while an alignment is being read: "Wow!!!!! See TeX the Program \S 309"
/// SHOULD count nesting of { }!!! when SCANNED (not digested)
#[inline(never)]
fn read_x_token_column_end(token: Token) -> Result<ColumnEndRead> {
  if align_group_count() != 0 {
    return Ok(ColumnEndRead::NotOne);
  }
  let Some((_atoken, atype, ahidden)) = is_column_end(&token) else {
    return Ok(ColumnEndRead::NotOne);
  };
  if in_number_scan() {
    // tex.web §440: a tab/row end is unexpandable inside a number
    // scan — it ends the scan and is re-read (and then acted on) by
    // the main loop. Batch 56bi.
    return Ok(ColumnEndRead::EndsNumberScan);
  }
  let reading_alignment = get_reading_alignment().unwrap();
  if let DigestedData::Alignment(data) = reading_alignment.data() {
    if atype == "span" && span_joins_text_box(data, token)? {
      return Ok(ColumnEndRead::Worked);
    }
    handle_template(data.borrow_mut(), token, atype, ahidden)?;
  } else {
    panic!("malformed alignmed was stored?");
  }
  // And *then* continue the main loop checks
  Ok(ColumnEndRead::Worked)
}

/// tex.web §791 `fin_col`: a `\span` ends its column without `unsave`, so what the cell assigns lasts over the spanned
/// columns: an `\omit`ted cell boxed as text keeps its box open when an `\omit` follows (`init_col`), as pst-node's
/// `\psspan` loop counts `\@multicnt` down in it (2503.06763). Whether it did; else the box closes at the `\span`.
fn span_joins_text_box(alignment: &RefCell<Alignment>, token: Token) -> Result<bool> {
  // (the box must be the innermost group, right in the cell's: in another one the column end errs, §1131 `do_endv`)
  // (§792 before §791's read: past the preamble's last column the `\span` goes to `handle_template`, its Error)
  if !alignment.borrow().in_omit_text_box()
    || !alignment.borrow().has_column_after_current()
    || !crate::stomach::frames_are_a_box(0)
    || get_frame_depth() < 3
    || !is_value_bound("alignCellGroup", Some(2))
  {
    return Ok(false);
  }
  let _token_guard = local_current_token_guard(token);
  // §791: `align_state:=1000000`, then the next non-blank non-call token, read as the cell-head peek reads it
  set_align_group_count(1000000);
  let next = loop {
    match read_x_token_cell_head()? {
      Some(t) if t.defined_as(&T_SPACE!()) => {}, // (§406: a `spacer`, an implicit one too)
      other => break other,
    }
  };
  let Some(next) = next else {
    return Ok(false);
  };
  // (an `\omit` of a `\multicolumn` is its own cell's, `MULTICOLUMN_OMITS`)
  if next.defined_as(&T_CS!("\\omit")) && alignment.borrow().multicolumn_omits() == 0 {
    alignment.borrow_mut().span_into_omitted_text_column()?;
    set_align_group_count(0); // §791 `init_col`: `\omit` leaves no u-part to read
    return Ok(true);
  }
  unread_one(next);
  Ok(false)
}

/// [`read_x_token`] of a token with no meaning: what it returns, or `None` to read again.
#[cold]
#[inline(never)]
fn read_x_token_undefined(token: Token) -> Result<Option<Token>> {
  if token.get_catcode() == Catcode::CS {
    // The LaTeX format may not be loaded yet (a document may use a
    // kernel CS before `\documentclass` — real LaTeX has no "before
    // the kernel"). If this is a kernel CS, pull the format in and
    // re-resolve rather than stubbing it as `<ltx:ERROR/>`. Fires at
    // most once per session; see `binding::kernel_autoload`.
    if crate::binding::kernel_autoload::try_autoload(&token) {
      unread_one(token); // Retry, now that the kernel is in state.
      return Ok(None);
    }
    // a command a refused class environment defines for its body (`kernel_autoload`)
    if crate::binding::kernel_autoload::try_refused_environment_definition(&token) {
      unread_one(token);
      return Ok(None);
    }
    // a stand-in named for the undefined name (`\chapter` in a class without chapters, OXIDIZED_DESIGN #734)
    if let Some(stand_in) = crate::binding::kernel_autoload::undefined_fallback(&token) {
      unread_one(stand_in);
      return Ok(None);
    }
    // a family the ar5iv preload provides on first use (`kernel_autoload::provide_on_first_use`, OXIDIZED_DESIGN #588)
    if crate::binding::kernel_autoload::provide_on_first_use(&token)? {
      unread_one(token);
      return Ok(None);
    }
    // (Perl `readXToken` returns the token it stubbed, Gullet.pm; one that reads as a conditional expands here)
    match generate_error_stub(&token, StubSite::Input)?.to_definition() {
      Some(defn) if defn.is_expandable() => {
        invoke_expansion(token, &defn)?;
        Ok(None)
      },
      _ => Ok(Some(token)),
    }
  } else {
    Ok(Some(token))
  }
}

/// Read the next raw line (string);
/// primarily to read from the Mouth, but keep any unread input!
/// Whether the gullet's unread (pushed-back) tokens include a non-space token.
///
/// Raw-line readers need this to interpret their FIRST [`read_raw_line`]
/// call. A `read_non_space` argument probe that found no `[` has crossed the
/// newline after `\begin{env}` and unread the BODY's first non-space
/// character — the "first raw line" is then real content, not the leftover of
/// the `\begin` line. A benign probe (`if_next` via `read_token`) unreads at
/// most the end-of-line SPACE token, so space-only pushback still means "the
/// first raw line is `\begin`-line leftover, discard it". See
/// `listings_sty::listings_read_raw_lines` (OXIDIZED_DESIGN #162).
pub fn pushback_holds_nonspace() -> bool {
  let gullet = gullet!();
  match gullet.runtime {
    Some(ref runtime) => runtime
      .pushback
      .iter()
      .any(|t| t.get_catcode() != Catcode::SPACE),
    None => false,
  }
}

/// The pending pushback as text, next-to-read first, left in place: what a raw
/// line reader would take before the mouth's line (see [`read_raw_line`]).
pub fn pushback_text() -> String {
  let gullet = gullet!();
  match gullet.runtime {
    Some(ref runtime) => Tokens::new(runtime.pushback.iter().rev().cloned().collect()).to_string(),
    None => String::new(),
  }
}

/// The current mouth line as raw text from column 0, left in place with the pushback.
pub fn peek_raw_current_line() -> Option<String> {
  gullet!()
    .runtime
    .as_ref()
    .and_then(|rt| rt.mouth.current_raw_line())
}

/// The current mouth line as raw text from column 0, DROPPING the pushback:
/// for a reader that knows the pushback holds tokens probed off this very
/// line (`pushback_holds_nonspace`), so the line comes back whole — with its
/// indentation and any catcode-9 characters the probe's tokenization lost.
pub fn read_raw_current_line_from_start() -> Option<String> {
  let mut gullet = gullet_mut!();
  match gullet.runtime {
    Some(ref mut runtime) => {
      runtime.pushback.clear();
      runtime.watch.note_len(0);
      runtime.mouth.read_raw_line_from_start()
    },
    None => None,
  }
}

/// [`read_raw_line`] from the current mouth with its input bytes decoded
/// through the declared input encoding (`Mouth::read_raw_line_decoded`); the
/// `.bib` reader's and `{verbatim}`'s line source. Pending pushback is taken
/// as `read_raw_line` takes it, and decoded with the rest of the line: a
/// pushed-back active byte prints as its Latin-1 character (a `{verbatim}`
/// wrapper whose optional-argument check peeked the body's first character
/// left a cp1251 first line as mojibake).
pub fn read_raw_line_decoded() -> Option<String> {
  let has_pushback = gullet!()
    .runtime
    .as_ref()
    .is_some_and(|runtime| !runtime.pushback.is_empty());
  if has_pushback {
    let line = read_raw_line()?;
    let gullet = gullet!();
    return Some(match gullet.runtime.as_ref() {
      Some(runtime) => runtime.mouth.decode_eight_bit(line),
      None => line,
    });
  }
  let mut gullet = gullet_mut!();
  gullet
    .runtime
    .as_mut()
    .and_then(|runtime| runtime.mouth.read_raw_line_decoded(false))
}

pub fn read_raw_line() -> Option<String> {
  // If we've got unread tokens, they presumably should come before the Mouth's raw data
  // but we'll convert them back to string.
  let mut gullet = gullet_mut!();
  if let Some(ref mut runtime) = gullet.runtime {
    // Vec-as-stack stores bottom-to-top, but the caller expects
    // "next to read" first — reverse the drained order to match the
    // old VecDeque drain(..) which was front-to-back (= next-to-read).
    let tokens: Vec<Token> = runtime.pushback.drain(..).rev().collect();
    runtime.watch.note_len(0);

    // TODO
    // let markers : Vec<&Token> = tokens.iter().filter(|t:Token| t.get_catcode() ==
    // Catcode::MARKER).collect(); if !markers.is_empty() {    // Whoops, profiling markers!

    // @tokens = grep { $_->getCatcode != Catcode::MARKER } @tokens;    // Remove
    // map { LaTeXML::Core::Definition::stopProfiling($_, 'expand') } @markers;
    // }

    // If we still have peeked tokens, we ONLY want to combine it with the remainder
    // of the current line from the Mouth (NOT reading a new line)
    if !tokens.is_empty() {
      Some(Tokens::new(tokens).to_string() + &runtime.mouth.read_raw_line(true).unwrap_or_default())
    } else {
      // Otherwise, read the next line from the Mouth.
      runtime.mouth.read_raw_line(false)
    }
  } else {
    None
  }
}

/// Give back the rest of the line a raw reader just read, as the current line of the input it came from, so the next
/// token or raw line is read from it and then from the lines after — one TeX input line (`\end{lstlisting} x
/// \begin{lstlisting}`: the second listing's raw reader reads its body from the following lines, 2408.11865). False
/// when tokens wait in front of it, which the line would then follow.
pub fn restore_raw_line_rest(rest: &str) -> bool {
  let mut gullet = gullet_mut!();
  match gullet.runtime.as_mut() {
    Some(runtime) if runtime.pushback.is_empty() => {
      runtime.mouth.restore_line_rest(rest);
      true
    },
    _ => false,
  }
}

//**********************************************************************
// Mid-level readers: checking and matching tokens, strings etc.
//**********************************************************************
// The following higher-level parsing methods are built upon readToken & `.

/// Read a single non-space token
pub fn read_non_space() -> Result<Option<Token>> {
  loop {
    match read_token()? {
      None => return Ok(None),
      Some(t) => {
        if t.get_catcode() != Catcode::SPACE {
          return Ok(Some(t));
        }
      },
    }
  }
}

/// Read a single expanded, non-space, token
pub fn read_x_non_space() -> Result<Option<Token>> {
  loop {
    match read_x_token(Some(false), false, None)? {
      None => return Ok(None),
      Some(t) => {
        if t.get_catcode() != Catcode::SPACE {
          return Ok(Some(t));
        }
      },
    }
  }
}

/// A directive describing to what degree a gullet reader should perform TeX's expansion
#[derive(Copy, Debug, Clone, PartialEq, Default)]
pub enum ExpansionLevel {
  // No expansion, reads currently present tokens
  #[default]
  Off,
  /// Expands while reading, but deferring `\the` and `\protected`
  Partial,
  /// Expands completely while reading
  Full,
}

/// Approximates TeX's scan_toks (but doesn't parse \def parameter lists)
/// and only optionally requires the openning "{".
///
/// It may return comments in the token lists.
/// `pack_parameters` packs the `#` parameters of a macro body (Perl's
/// `$macrodef`, `Tokens::pack_parameters`). What happens when a file ends
/// inside the read is the [`ScannerStatus`]'s business, not this flag's: see
/// [`read_definition_body`] and [`read_balanced_text`] for the scans that set
/// one, and [`recover_at_file_end`].
/// If `require_open` is true, the opening T_BEGIN has not yet been read, and is required.
///
/// If `toplevel` is true, it will automatically close empty mouths as it reads,
/// and will also fully expand macros (unless overridden by `expansion_level` being explicitly Off).
pub fn read_balanced(
  expansion_level: ExpansionLevel,
  pack_parameters: bool,
  require_open: bool,
) -> Result<Tokens> {
  Ok(read_balanced_with_close(expansion_level, pack_parameters, require_open)?.0)
}

/// A definition body: tex.web §473 `scan_toks(true, xpand)`, read at
/// `defining` status with its `#` parameters packed (`\def`, `\edef`, via the
/// `DefPlain`/`DefExpanded` parameter types). A file that ends inside it ends
/// the definition there (§339). TeX names the macro being defined; the body
/// reader does not know it, so the report says "definition" alone.
pub fn read_definition_body(expansion_level: ExpansionLevel) -> Result<Tokens> {
  let _status = set_scanner_status(ScannerStatus::Defining, None);
  read_balanced(expansion_level, true, true)
}

/// A balanced text: tex.web §473 `scan_toks(false, xpand)` (eTeX
/// `scan_general_text`), read at `absorbing` status for the command being
/// executed (`\write`, `\uppercase`, `\detokenize`, `\toks=`, the pdfTeX
/// texts …). A file that ends inside it ends the text there (§339).
pub fn read_balanced_text(expansion_level: ExpansionLevel, require_open: bool) -> Result<Tokens> {
  let _status = set_scanner_status(ScannerStatus::Absorbing, get_current_token());
  read_balanced(expansion_level, false, require_open)
}

/// [`read_balanced`] that also hands back the CLOSE token that ended the
/// group (`None` when the read ran out or found no opening brace). A
/// delimited reader stores a matched group verbatim (tex.web §392-398
/// `macro_call`'s `store_new_token(cur_tok)` — the argument keeps the braces
/// it was scanned with; the single-group outer-brace strip is §399-400, by
/// catcode). Diverges from Perl's canonical `T_END` (Gullet.pm:661/674),
/// OXIDIZED_DESIGN_DIVERGENCES #224. chemfig scans `(…)`
/// submols with `(`/`)` given catcodes 1/2 (chemfig.tex:1315-1324) and a
/// canonical `}` in their place re-tokenized as a real end-brace in the next
/// `\scantokens`, unbalancing it (chemexec/chemnum, sweep 74).
pub fn read_balanced_with_close(
  expansion_level: ExpansionLevel,
  pack_parameters: bool,
  require_open: bool,
) -> Result<(Tokens, Option<Token>)> {
  use ExpansionLevel::*;
  let mut close: Option<Token> = None;
  // NOTE: no align-ledger localization and no entry compensator here.
  // tex.web's `scan_toks` (§473-482) does NOT touch `align_state`: every
  // scanned brace counts on the live ledger, and the opening `{` of the
  // balanced text (counted by the caller for `require_open=false`, or by
  // the read below) is itself what keeps the ledger ≥1 inside, so `&`
  // cannot fire the alignment interrupt mid-argument. Perl instead
  // localizes ALIGN_STATE to 1000000 with an entry `--` compensator
  // (Gullet.pm readBalanced); that ERASES the interior net effect, so
  // expl3 brace-tricks (`\if_true: { \else: } \fi:` pairs whose halves
  // travel through different reads) drift the ledger permanently and a
  // later cell-top `&` goes stray (Perl shares that failure; l3doc
  // `{function}` repro). See [`unread_expansion`] for the pushback half
  // of the same protocol.
  // let startloc = if lookup_verbosity() > 0 { Some(get_locator()) } else { None };
  // Do we need to expand to get the { ???
  if require_open {
    let token_opt = if expansion_level != Off {
      // TeX's scan_left_brace uses plain get_x_token: \protected macros
      // EXPAND while hunting the required `{` — protection inhibits
      // expansion only during body absorption (live-probed pdflatex
      // 2026-08-31: `\protected\def\pp{{abc}}\expanded\pp` typesets abc).
      // With the default (toplevel) expansion this errored on every
      // `\xinttheexpr` (`\expanded\csname XINTexprprint…` is \protected) —
      // the ~16-doc `expected:{` xint cluster. #161-family fidelity fix.
      // Guard: cluster_package_guards::expanded_protected_brace_hunt.
      read_x_token(Some(false), false, Some(true))?
    } else {
      read_token()?
    };
    let is_open = match token_opt {
      None => false,
      Some(token) => {
        token.get_catcode() == Catcode::BEGIN
          || with_meaning(
            &token,
            |m| matches!(m, Some(Stored::Token(t)) if *t == T_BEGIN!()),
          )
      },
    };
    if !is_open {
      // Push the token back so subsequent reads (especially alignment `&`,
      // newline `\\`, or `\end{tabular}`) recover gracefully when an
      // upstream macro had a required `{}` arg with no `{...}` available
      // (e.g. mn2e/multirow with a missing 3rd arg — 0903.4199 cascade).
      // Without this, the consumed `&` was lost from alignment context,
      // turning a 1-error "missing arg" into a 10001-cap `&`-cascade.
      if let Some(t) = token_opt {
        unread_one(t);
      }
      Error!("expected", "{", s!("Expected opening '{{'"));
      return Ok((Tokens!(), None));
    }
  }
  // Pre-size the token accumulator: most balanced reads are short
  // macro arguments (~4–16 tokens). This skips the Vec's early
  // doublings that the callgrind profile attributes to
  // `raw_vec::finish_grow` (1% of total instructions in read_balanced
  // alone).
  let mut tokens: Vec<Token> = Vec::with_capacity(16);
  let mut level = 1;
  loop {
    // Combined checkpoint + raw read: this loop reads RAW (pushback / mouth,
    // not via read_token/read_x_token) — without its own checkpoint,
    // `\edef`-body expansion loops (`\def\x{a\x}\edef\y{\x}`) bypass the
    // token/pushback limits AND the expansion cycle guard, and grind to the
    // multi-GB process watchdog instead of a clean early Fatal. Comments
    // (pending ones included) are kept in the result via the `Into` sink.
    let next_token = match read_internal_token_checked(CommentSink::Into(&mut tokens))? {
      // No runtime mid-balanced-read (fatal recovery): degrade as an
      // exhausted opaque boundary below. (The old inline read would have
      // panicked on a vanished runtime; end-of-input is the graceful
      // equivalent — unreachable in a healthy conversion.)
      CheckedRead::NoRuntime | CheckedRead::Exhausted => None,
      CheckedRead::Tok(t) => Some(t),
    };
    // ProgressStep() if ($$self{progress}++ % $TOKEN_PROGRESS_QUANTUM) == 0;
    match next_token {
      // Mouth exhausted mid-balanced-read: mirror read_x_token / tex.web get_next
      // §362-365 — a transparent autoclose injection (\scantokens, raw_tex) is
      // part of the current logical stream, so drain it and resume the enclosing
      // mouth rather than reporting an unbalanced read. xint's
      // `\edef\X{\scantokens{...}}` opens an autoclose mouth mid-edef whose
      // matching `}` lives in the PARENT file; not crossing breaks the read at the
      // boundary and leaks `\xintexprSafeCatcodes`' `\begingroup`, corrupting
      // everything after. SURPASS-PERL: Perl readBalanced (Gullet.pm:466) `last`s
      // here and also fails this xint input.
      //
      // Gate on the mouth KIND, not just the autoclose bit: `\input` file
      // mouths are ALSO opened autoclose, and a truncated/unbalanced included
      // file must ERROR like TeX ("File ended while scanning use of …") and
      // Perl — not silently absorb the parent document into the argument
      // (PR_READINESS should-fix 9). Only string/literal injections
      // (\scantokens, RawTeX) are transparent to a balanced read.
      //
      // The `boundary` check narrows it further, because "literal mouth" is not
      // by itself evidence of a continuation: `\ProcessBibTeXEntry` also hands
      // an entry to `Mouth::new` (bibtex.rs, Perl BibTeX.pool L165-166), and
      // there one runaway field — a bare `%` in a title is enough — used to
      // swallow every following entry AND `\end{bibtex@bibliography}`, emptying
      // the whole bibliography while reporting a single error. Perl keeps all
      // the other entries. Such a mouth declares itself
      // [`BalancedBoundary::Opaque`].
      //
      // What counts as a file is the input LEVEL, not how it is read: a file
      // held in memory (filecontents, an `\openout` file) is read from a
      // string but ends like any file ([`crate::mouth::Mouth::is_file_level`]).
      // At a file's end TeX closes the file and recovers by the scanner status
      // (tex.web §362 `check_outer_validity`, §338-339; [`recover_at_file_end`]):
      // a definition or a text gets a `}` and the enclosing input goes on, so
      // the rest of the document is kept; a macro argument abandons its call.
      // At normal status the read keeps the stop and the error below.
      // Guards: `vfs_file_end::*`, `scanner_status::*`.
      None => {
        let (autoclosed, file_level, transparent) = {
          let gullet = gullet!();
          let has_parent = !gullet.mouthstack.is_empty();
          gullet.runtime.as_ref().map_or((false, false, false), |r| {
            (
              r.autoclose && has_parent,
              r.mouth.is_file_level(),
              r.boundary == BalancedBoundary::Transparent,
            )
          })
        };
        if autoclosed && transparent && !file_level {
          close_mouth(false)?;
          continue;
        }
        match recover_at_file_end()? {
          FileEndRecovery::Inserted => continue,
          FileEndRecovery::Abandoned => {
            // The call drops this argument; retract its unmatched braces from
            // the alignment ledger as §392 does (`align_state-unbalance`).
            set_align_group_count(align_group_count() - level);
            note_runaway_tokens(tokens);
            return Ok((Tokens!(), None));
          },
          FileEndRecovery::NotARunaway => break,
        }
      },
      // A `\par` in a non-`\long` macro's braced argument ends the call (tex.web §399): drop the group, retracting
      // its unmatched braces as §396 does (`align_state-unbalance`).
      Some(token) if is_par_ending_argument(&token) => {
        set_align_group_count(align_group_count() - level);
        abandon_argument_at_par(token, false);
        return Ok((Tokens!(), None));
      },
      Some(token) => match token.get_catcode() {
        Catcode::CS if token.text == pin!("\\dont_expand") => {
          if let Some(next_t) = read_token()? {
            if is_par_ending_argument(&next_t) {
              set_align_group_count(align_group_count() - level);
              abandon_argument_at_par(next_t, false);
              return Ok((Tokens!(), None));
            }
            tokens.push(next_t); // Pass on NEXT token, unchanged.
          }
        },
        // The v-part's `}` of a template that braces its cells (latex.ltx:15760-15763 `{eqnarray}`'s
        // `$\displaystyle{##}$`, amsmath's templates), carried as latexml_engine tex_box.rs `\lx@template@egroup`:
        // an argument read when a column end fires at alignment count 0 meets it (the cell's `}` closed the
        // template's `{`, so the argument's `{` holds the count at 0, tex.web §342), and as the explicit `}` it is in
        // TeX it closes the argument (§392). `a^{b}_c} - \frac{x}{y_{d}&=& 0.` in an eqnarray: `\frac`'s second
        // argument is `y_{d}`, as in pdflatex (0 errors); before, the argument ran past the template to the end of the
        // document (0902.2869, from line 409). The count is left as the primitive leaves it: the template's braces
        // are invisible to it (§324 resets it after the u-part). Guard
        // `perfect_kernel_batch69c::eqnarray_cell_braces_balance_across_the_template`.
        Catcode::CS if token.text == pin!("\\lx@template@egroup") => {
          level -= 1;
          if level <= 0 {
            close = Some(T_END!());
            break;
          }
          tokens.push(T_END!());
        },
        Catcode::END => {
          // Perl Gullet.pm L476: track ALIGN_STATE for } inside readBalanced
          decrement_align_group_count();
          level -= 1;
          if level <= 0 {
            close = Some(token);
            break;
          }
          tokens.push(token);
        },
        Catcode::BEGIN => {
          // Perl Gullet.pm L482: track ALIGN_STATE for { inside readBalanced
          increment_align_group_count();
          level += 1;
          tokens.push(token);
        },
        cc => {
          // Wow!!!!! See TeX the Program \S 309
          // Not sure if this code still applies within scan_toks???
          // SHOULD count nesting of { }!!! when SCANNED (not digested)
          if has_reading_alignment()
            && align_group_count() == 0
            && let Some((_atoken, atype, ahidden)) = is_column_end(&token)
          {
            match get_reading_alignment().unwrap().data() {
              DigestedData::Alignment(data) => {
                handle_template(data.borrow_mut(), token, atype, ahidden)?;
              },
              _ => {
                panic!("malformed alignmed was stored?");
              },
            }
            continue;
          }
          // Note: use general-purpose lookup, since we may reexamine $defn below
          if expansion_level != Off && cc.is_active_or_cs() {
            if let Some(character) = shorthand_in_a_key(&token) {
              tokens.push(character);
              continue;
            }
            // Borrow the stored meaning via with_meaning so the Stored
            // enum is not cloned per token. We extract (a) whether a
            // meaning exists at all (for the undefined-CS diagnostic
            // below) and (b) the Rc<dyn Definition> if it's a proper
            // definition — both are cheap (bool + Rc-clone).
            let (has_meaning, defn_opt) =
              with_meaning(&token, |m| (m.is_some(), m.and_then(|s| s.to_definition())));
            if let Some(defn) = defn_opt {
              if defn.is_expandable()
                && (!defn.is_protected() || expansion_level == Full)
                && (expansion_level == Full || !optional_arg_protected(&defn))
              {
                check_token_list(tokens.len())?; // (here alone: a loop comes back to an expansion)
                let _token_guard = local_current_token_guard(token);
                // A closure that expands its argument (`Expand!`, `\lx@ifundefined`) recurses into this read, past
                // `read_x_token`'s depth count: count it too, so `\def\x{\@ifundefined{\x}{}{}}` ends in the
                // recursion Fatal (TeX: "capacity exceeded [input stack size]"), not a stack overflow (CCJNL397).
                let mut expansion = {
                  let _depth_guard = ExpandDepthGuard::enter()?;
                  crate::stack_guard::maybe_grow(|| defn.invoke(false))?
                };
                crate::token::inherit_field_prov(token.prov, &mut expansion);
                if expansion.is_empty() {
                  continue;
                }
                // If a special \the type command, push the expansion directly into the result
                // Well, almost directly: handle any MARKER tokens now, and possibly un-pack T_PARAM
                //
                // Perl `Gullet.pm:505` checks `$$defn{cs}[0]` — the Lt-aliases (e.g.
                // `Lt('\\exp_not:n','\\unexpanded')`) share the SAME Definition, so its cs
                // field IS `\unexpanded`. The dump now writes such a copy as `PA` (the same
                // definition too); the alias check remains for a by-value copy that carries
                // alias=`\unexpanded` (`dump_reader`), so the DEFERRED_COMMANDS gate still fires
                // for it inside `\edef` bodies. Without that gate, expl3's `\seq_gpush:Nn`
                // (`\exp_not:n` wrapping `\__seq_item:n {…}`) loses its item — re-expanded into
                // the expandable-error trap, leaving the seq stack empty and triggering
                // `extra-pop-label`/`\q_no_value`-recursion cascades during `\@pushfilename`.
                let cs_matches = DEFERRED_COMMANDS.contains(&defn.get_cs().text);
                let alias_matches = defn
                  .get_alias()
                  .map(|a| DEFERRED_COMMANDS.contains(&arena::pin(a)))
                  .unwrap_or(false);
                if expansion_level != Full && (cs_matches || alias_matches) {
                  for t in expansion.unlist() {
                    match t.get_catcode() {
                      Catcode::MARKER => handle_marker(t),
                      Catcode::PARAM if pack_parameters => {
                        // "unpack" to cover the packParameters at end!
                        tokens.push(t);
                        tokens.push(t);
                      },
                      _ => tokens.push(t),
                    }
                  }
                } else {
                  // otherwise, prepend to pushback to be expanded further.
                  unread_expansion(expansion);
                }
                continue;
              }
            } else if cc == Catcode::CS && !has_meaning {
              // a family provided on first use is defined now and read again (`kernel_autoload`)
              if crate::binding::kernel_autoload::provide_on_first_use(&token)? {
                unread_one(token);
                continue;
              }
              // cs SHOULD have defn by now; report early!
              let stub = generate_error_stub(&token, StubSite::BalancedText)?;
              // An `\ifX` its text closes is expanded as the `\iffalse` it reads as, as any conditional of the text
              // is: stored, it ran off from the macro's use, its `\else`/`\fi` expanded here as strays (2105.10246,
              // tudscrbook.cls:4887 `\edef…{…\ifGm@includemp includemp=true,\else …\fi…}`). OD #1269.
              if let Some(defn) = stub.to_definition().filter(|defn| defn.is_expandable()) {
                invoke_expansion(token, &defn)?;
                continue;
              }
            }
          }
          // Return the token — EXCEPT a `\special_relax` (noexpand'd) family token
          // collected into an expanded token list reverts to its plain shadowed
          // identity: TeX's no_expand_flag is transient (tex.web §1149-1153), so
          // `\edef`/`\xdef` store the PLAIN token, not a relax marker (etex ground
          // truth: `\def\s{\noexpand\s}\edef\r{\romannumeral0\s}` → `\meaning\r` =
          // "macro:->\s", xint's f-stop idiom). Otherwise the family token persists
          // into the `\edef` body and a later number scan hits "Missing number".
          // Gated on CS/active so the hot per-token push pays only a catcode check.
          if cc.is_active_or_cs() {
            tokens.push(token.noexpand_shadowed().unwrap_or(token));
          } else {
            tokens.push(token);
          }
        },
      },
    }
  }
  if level > 0 {
    // Reached for a genuinely unbalanced read: a balancing end in a LITERAL
    // (string-injection) mouth IS recognized via the autoclose crossing above;
    // a FILE boundary deliberately is not (TeX/Perl parity — "file ended
    // while scanning"), so a truncated \input lands here with the loud Error.
    // TODO: add the startloc details
    // my $loc_message = $startloc ? ("Started at " . ToString($startloc)) : ("Ended at " .
    // ToString($self->getLocator));
    Error!(
      "expected",
      "}",
      "Gullet->readBalanced ran out of input in an unbalanced state"
    );
  }
  if tokens.is_empty() {
    Ok((Tokens!(), close))
  } else {
    Ok((
      if pack_parameters {
        Tokens::new(tokens).pack_parameters()?
      } else {
        Tokens::new(tokens)
      },
      close,
    ))
  }
}

/// The first token a keyword is matched with: tex.web §407 `scan_keyword` skips every space before the keyword's first
/// letter, one that comes from expansion too (`\def\x{ to 3cm}` in `\hbox\x{…}`: 1303.1731, 1310.8264, 1408.4655).
#[inline]
fn read_keyword_head() -> Result<Option<Token>> {
  loop {
    let next = read_x_token(Some(false), false, None)?;
    if !next.as_ref().is_some_and(is_space_or_implicit_space) {
      return Ok(next);
    }
  }
}

/// Match the input against a set of keywords; Similar to readMatch, but the keywords are strings,
/// and Case and catcodes are ignored; additionally, leading spaces are skipped.
/// AND, macros are expanded.
///
/// Perf: zero-allocation char-wise comparison against each keyword.
/// The previous version allocated two Strings per char-match (via `to_uppercase()`
/// and `char::to_string()`), which was expensive in hot parameter parsing loops.
pub fn read_keyword<'k>(keywords: &[&'k str]) -> Result<Option<&'k str>> {
  skip_spaces()?;
  // One token per matched char, unread on no-match; one buffer for every keyword tried (`read_unit`'s ten).
  let mut matched = Vec::new();
  // (a keyword tried after the first starts at the token the first one put back)
  let mut at_head = true;
  for keyword in keywords.iter() {
    let mut ok = true;
    for expected in keyword.chars() {
      let next = if std::mem::take(&mut at_head) {
        read_keyword_head()?
      } else {
        read_x_token(Some(false), false, None)?
      };
      let Some(tok) = next else {
        ok = false;
        break;
      };
      // Compare char-by-char against the token's text, case-insensitively.
      let eq = tok.with_str(|s| {
        let mut it = s.chars();
        match it.next() {
          Some(c) if it.next().is_none() => {
            // single-char token: case-insensitive compare
            c.to_uppercase().eq(expected.to_uppercase())
          },
          _ => false,
        }
      });
      matched.push(tok);
      if !eq {
        ok = false;
        break;
      }
    }
    if ok {
      return Ok(Some(keyword));
    } else {
      // scan_keyword backs up the plain tokens it read (tex.web §407): a
      // `\noexpand`'d one goes back as its plain self (see `unread_scanned`).
      unread_iter(
        matched
          .drain(..)
          .map(|token| token.noexpand_shadowed().unwrap_or(token)),
      );
    }
  }
  Ok(None)
}

/// Return a (balanced) sequence tokens until a match against one of the Tokens in @delims.
///
/// Note that Braces on input hides the contents from matching,
/// so this assumes there wont be braces in $delim!
/// But, see readUntilBrace for that case.
/// Reads until the delimiter tokens match. Returns `None` when input RAN OUT
/// before the delimiter appeared (everything consumed is unread first) —
/// mirroring Perl `Gullet::readUntil`'s undef (Gullet.pm L683-685), so an
/// `Until:` parameter can raise the Perl-faithful per-iteration "Missing
/// argument" Error instead of silently yielding empty. The silent empty made
/// zero-progress delimited-scan loops (fancyvrb `\FancyVerbGetLine#1^^M`
/// rescanning a replayed tail after an error stub swallowed its sentinel —
/// willowtreebook) spin to the 50k-box Stomach:Recursion fatal; with the
/// distinguishable EOF the TooManyErrors latch ends them like Perl's
/// MAX_ERRORS does, naming the looping macro. A MATCHED delimiter with empty
/// content stays `Some(empty)` — legitimate `\def\foo#1;{…}\foo;` args.
/// Is the gullet at the TRUE end of all input — no mouth left beneath the
/// current one and no `reading_from_mouth` context open? A delimited read
/// that misses its delimiter here has really run off the end of the
/// document (tex.web §338 "File ended while scanning use of"), as opposed
/// to the artificial end of an isolated reading context, where the
/// enclosing stream would still hold the delimiter.
pub fn at_end_of_all_input() -> bool {
  let g = gullet!();
  g.mouthstack.is_empty() && g.ctx_stack.is_empty()
}

/// A required argument of `spec` whose reader ran out: at the true end of all input Perl's "Missing argument" Error
/// (Parameter.pm:93-97), the call then running on the reader's empty value; an isolated mouth's end stays quiet.
///
/// A later macro call missing the same argument (same macro, same spec) with no less input left is a scanner
/// re-requesting it from the put-back, which Perl reruns to its error cap (ifthen's `\@tempc`, `\@iforloop`, fancyvrb
/// `\FV@Scan`): TeX's runaway, "File ended while scanning use of", the call abandoned (tex.web §338-339, §392;
/// [`abandon_runaway_call`]) and the put-back read on. Every later call of it is abandoned too, reported once: a loop
/// broken there re-enters from the put-back. One that consumed input is a new call, run as Perl runs it (a caption
/// typeset after its measuring, PiCTeX's `\put`s). Witnesses 2511.11682, 2510.17429 (500 Errors to the cap).
pub fn note_missing_argument(object: &str, spec: &str) -> Result<()> {
  if !at_end_of_all_input() {
    return Ok(());
  }
  let caller = get_current_token();
  let runaway = {
    let gullet = &mut *gullet_mut!();
    // At the true end the input left is the pushback: the reader that ran out put back what it scanned.
    let left = gullet.runtime.as_ref().map_or(0, |r| r.pushback.len());
    let matching = gullet.scanner_status == ScannerStatus::Matching;
    match gullet.true_end_misses.entry((caller, spec.to_string())) {
      Entry::Vacant(miss) => {
        miss.insert((left, false));
        None
      },
      Entry::Occupied(mut miss) => {
        let (last, abandoned) = *miss.get();
        if matching && (abandoned || left >= last) {
          miss.insert((left, true));
          Some(Runaway::TrueEnd { first: !abandoned })
        } else {
          miss.insert((left, abandoned));
          None
        }
      },
    }
  };
  if let Some(runaway) = runaway {
    let mut gullet = gullet_mut!();
    if gullet.runaway_argument.is_none() {
      gullet.runaway_argument = Some(runaway);
    }
    return Ok(());
  }
  let caller = caller.map(|t| t.to_string()).unwrap_or_default();
  Error!(
    "expected",
    object,
    s!("Missing argument {spec} at end of input"),
    s!("while reading the arguments of {caller}")
  );
  Ok(())
}

/// A token argument, or `\relax` when the input ran out (after [`note_missing_argument`]): the no-op stand-in a
/// primitive's coercion accepts.
pub fn token_or_relax(token: Option<Token>, spec: &str) -> Result<Token> {
  match token {
    Some(token) => Ok(token),
    None => {
      note_missing_argument(spec, spec)?;
      Ok(T_CS!("\\relax"))
    },
  }
}

/// Whether a `\par` read after the tokens in `ring` continues a partial match of the delimiter `want`: some prefix
/// of `want` ends in `\par` and the ring's last tokens are the rest of that prefix (tex.web §397's partial match).
fn continues_partial_match(ring: &VecDeque<Token>, want: &[Token]) -> bool {
  let par = T_CS!("\\par");
  (1..=want.len()).any(|k| {
    want[k - 1] == par
      && k - 1 <= ring.len()
      && ring
        .iter()
        .skip(ring.len() + 1 - k)
        .eq(want[..k - 1].iter())
  })
}

pub fn read_until(delim: &Tokens) -> Result<Option<Tokens>> {
  // Pre-size like `read_balanced`: the accumulator is grown one token at a time
  // in the loops below, so an unsized `Vec::new()` pays the 0→1→2→4→8 doubling
  // reallocations on every call. 16 covers the common short delimited read in a
  // single allocation (a top `grow_one` site in the allocation profile).
  let mut tokens: Vec<Token> = Vec::with_capacity(16);
  let mut nbraces = 0;
  let want = delim.unlist_ref();
  let ntomatch = want.len();
  let mut has_matched;

  if ntomatch == 1 {
    let want = &want[0];
    // The `\par` §395 inserts at a `}`, read next.
    let mut inserted: Option<Token> = None;
    loop {
      let was_inserted = inserted.is_some();
      let token = match inserted
        .take()
        .map_or_else(read_token, |par| Ok(Some(par)))?
      {
        Some(t) => t,
        None => {
          // A delimited macro argument that runs off a file's end abandons
          // its call (`recover_at_file_end`), which drops the argument.
          if argument_ran_off_a_file()? {
            note_runaway_tokens(tokens);
            return Ok(Some(Tokens!()));
          }
          // Ran out! Unread and report the distinguishable EOF. A marked
          // `\scantokens` mouth has already delivered its `\everyeof`
          // payload as its last tokens (`eof_seen`), so this is the true end.
          unread(Tokens::new(tokens));
          return Ok(None);
        },
      };
      // Perl: check direct match OR \special_relax smuggling (Gullet.pm line 662)
      if token == *want || special_relax_matches(&token, want) {
        break;
      }
      // After the delimiter test, as tex.web §392 orders them: a `\par` delimiter is matched, any other `\par`
      // ends a non-`\long` macro's call.
      if is_par_ending_argument(&token) {
        abandon_argument_at_par(token, was_inserted);
        return Ok(Some(Tokens!()));
      }
      if is_extra_brace_in_argument(&token) {
        if brace_ends_bib_argument(token) {
          return Ok(Some(Tokens::new(tokens)));
        }
        inserted = Some(insert_par_at_extra_brace(token)?);
        continue;
      }
      match token.get_catcode() {
        Catcode::MARKER => {
          // would have been handled by readToken, but we're bypassing
          handle_marker(token);
        },
        Catcode::BEGIN => {
          // And if it's a BEGIN, copy till balanced END
          nbraces += 1;
          tokens.push(token);
          let (balanced_arg, close) = read_balanced_with_close(ExpansionLevel::Off, false, false)?;
          if argument_runaway() {
            note_runaway_tokens(tokens);
            return Ok(Some(Tokens!()));
          }
          if !balanced_arg.is_empty() {
            tokens.extend(balanced_arg.unlist());
          }
          // The group's OWN close (tex.web §392), not a canonical `}`.
          tokens.push(close.unwrap_or_else(|| T_END!()));
        },
        _ => {
          tokens.push(token);
        },
      }
    }
  } else {
    let mut ring = VecDeque::new();
    let mut inserted: Option<Token> = None;
    let mut met_brace = false;
    loop {
      // prefill the required number of tokens
      while ring.len() < ntomatch {
        let was_inserted = inserted.is_some();
        let token = match inserted
          .take()
          .map_or_else(read_token, |par| Ok(Some(par)))?
        {
          Some(t) => t,
          None => {
            if argument_ran_off_a_file()? {
              tokens.extend(ring);
              note_runaway_tokens(tokens);
              return Ok(Some(Tokens!()));
            }
            // Ran out! Unread and report the distinguishable EOF.
            // The partial ring is DROPPED, not unread — replaying a
            // half-matched delimiter prefix into the stream re-tokenizes
            // it under current catcodes (l3doc `_`-laden names became
            // double-subscript cascades: spath3 1→1001, 2026-09-01).
            unread(Tokens::new(tokens));
            return Ok(None);
          },
        };
        // A `\par` that continues a partial match of the delimiter is accepted quietly (tex.web §397); any other
        // ends a non-`\long` macro's call (§392).
        if is_par_ending_argument(&token) && !continues_partial_match(&ring, want) {
          abandon_argument_at_par(token, was_inserted);
          return Ok(Some(Tokens!()));
        }
        if is_extra_brace_in_argument(&token) {
          if brace_ends_bib_argument(token) {
            tokens.extend(ring);
            return Ok(Some(Tokens::new(tokens)));
          }
          let par = insert_par_at_extra_brace(token)?;
          // A delimiter starting with `\par` takes the inserted one and meets the `}` again: TeX loops to its error cap;
          // the second `}` ends the call.
          if met_brace {
            abandon_argument_at_par(par, true);
            return Ok(Some(Tokens!()));
          }
          met_brace = true;
          // The `}` ends any partial match (§397): the ring's tokens are the argument's.
          tokens.extend(ring.drain(..));
          inserted = Some(par);
          continue;
        }
        // Perl: $$token[1] == CC_BEGIN — direct catcode check. A `{` that completes the delimiter (one ending in `{`,
        // from a parameter text's closing `#{`) is its last token: tex.web §392 compares the token with the delimiter
        // before it takes a `{` as a group.
        if token.get_catcode() == Catcode::BEGIN
          && !(ring.len() + 1 == ntomatch
            && token == want[ntomatch - 1]
            && ring
              .iter()
              .zip(want.iter())
              .all(|(have, wanted)| have == wanted))
        {
          // read balanced, and refill ring.
          nbraces += 1;
          // the ring empties into the tokens: the scan retries with a fresh one
          for r_token in std::mem::take(&mut ring) {
            tokens.push(r_token);
          }
          tokens.push(token);
          let (balanced_arg, close) = read_balanced_with_close(ExpansionLevel::Off, false, false)?;
          if argument_runaway() {
            note_runaway_tokens(tokens);
            return Ok(Some(Tokens!()));
          }
          if !balanced_arg.is_empty() {
            tokens.append(&mut balanced_arg.unlist());
          }
          tokens.push(close.unwrap_or_else(|| T_END!())); // the group's own close
        } else {
          ring.push_back(token);
        }
      }
      has_matched = &ring == want; // Test match
      if has_matched {
        break;
      } // Matched all!
      if let Some(ring_token) = ring.pop_front() {
        tokens.push(ring_token);
      }
    }
  }
  // Notice that IFF the arg looks like {balanced}, the outer braces are stripped
  // so that delimited arguments behave more similarly to simple, undelimited arguments.
  // Perl: ($nbraces == 1) && ($tokens[0][1] == CC_BEGIN) && ($tokens[-1][1] == CC_END)
  if nbraces == 1
    && tokens.first().unwrap().get_catcode() == Catcode::BEGIN
    && tokens.last().unwrap().get_catcode() == Catcode::END
  {
    tokens.remove(0);
    tokens.pop();
  }
  Ok(Some(Tokens::new(tokens)))
}

/// Convenience method wrapping around `read_until` — EOF degrades to empty
/// (callers that need to distinguish use `read_until` directly).
/// Expanding delimited scan: read tokens with full expansion up to (and
/// consuming) `until`, copying brace groups unexpanded once opened. The
/// `XUntil:` parameter type's reader (Perl `Parameters.pm` `XUntil`, after
/// PR #2767 "should only expand, not digest": a bare token push is all that
/// remains). A `\noexpand`'d token collected here reverts to its plain
/// shadowed identity, as in `read_balanced`: TeX's no_expand_flag is
/// transient (tex.web §1149-1153), so a `\protect\cs ` pair produced under
/// `\@unexpandable@protect` is stored as the plain pair, not relax markers.
pub fn read_x_until(until: &Token) -> Result<Tokens> {
  Ok(read_x_until_any(std::slice::from_ref(until))?.0)
}

/// [`read_x_until`] up to the first of `untils`, returned with the text (`None` when the input ran out).
pub fn read_x_until_any(untils: &[Token]) -> Result<(Tokens, Option<Token>)> {
  let mut tokens: Vec<Token> = Vec::new();
  while let Some(token) = read_x_token(Some(false), false, None)? {
    check_token_list(tokens.len())?;
    if untils.contains(&token) {
      return Ok((Tokens::new(tokens), Some(token)));
    } else if token.get_catcode() == Catcode::BEGIN {
      tokens.push(token);
      tokens.extend(read_balanced(ExpansionLevel::Off, false, false)?.unlist());
      if argument_runaway() {
        // The group ran off a file's end: the call is abandoned (§392).
        note_runaway_tokens(tokens);
        return Ok((Tokens!(), None));
      }
      tokens.push(T_END!());
    } else if token.get_catcode().is_active_or_cs() {
      tokens.push(token.noexpand_shadowed().unwrap_or(token));
    } else {
      tokens.push(token);
    }
  }
  Ok((Tokens::new(tokens), None))
}

pub fn read_until_token(t: Token) -> Result<Tokens> {
  Ok(read_until(&Tokens!(t))?.unwrap_or_default())
}
/// reads until it encounters a Catcode::BEGIN token
/// Note: Perl uses `$$token[1] == CC_BEGIN` (catcode check, not defined_as)
pub fn read_until_brace() -> Result<Option<Tokens>> {
  let mut tokens = Vec::new();
  loop {
    match read_token()? {
      Some(token) if token.get_catcode() == Catcode::BEGIN => {
        unread_one(token); // Unread with proper agc adjustment
        break;
      },
      Some(token) if is_par_ending_argument(&token) => {
        abandon_argument_at_par(token, false);
        return Ok(None);
      },
      // The `\par` inserted at a `}` is no `{`: it ends the call (§395).
      Some(token) if is_extra_brace_in_argument(&token) => {
        if brace_ends_bib_argument(token) {
          break;
        }
        abandon_argument_at_par(insert_par_at_extra_brace(token)?, true);
        return Ok(None);
      },
      Some(token) => tokens.push(token),
      None => {
        // A `#{`-delimited macro argument that runs off a file's end: the
        // call is abandoned (tex.web §392).
        if argument_ran_off_a_file()? {
          note_runaway_tokens(std::mem::take(&mut tokens));
        }
        break;
      },
    }
  }
  if tokens.is_empty() {
    Ok(None)
  } else {
    let tks = Tokens::new(tokens);
    Ok(Some(tks))
  }
}

thread_local! {
  /// e-TeX `\ifincsname` (etex.ch "Implement \ifincsname"): depth of the
  /// `\csname…\endcsname` scans in progress. utf8.def:55-90's octet handlers
  /// test it to keep a non-ASCII character LITERAL in a name instead of
  /// expanding to its LICR (clefval's `\csname V@a§b\endcsname`). Nest-safe
  /// via `CsnameScope`'s `Drop`, so an early error return still unwinds it.
  static CSNAME_DEPTH: Cell<u32> = const { Cell::new(0) };
}
struct CsnameScope;
impl Drop for CsnameScope {
  fn drop(&mut self) { CSNAME_DEPTH.set(CSNAME_DEPTH.get().saturating_sub(1)); }
}
/// True while a `\csname…\endcsname` name is being scanned.
pub fn in_csname() -> bool { CSNAME_DEPTH.get() > 0 }

/// Fully expand `tokens` as the name inside a `\csname…\endcsname`
/// (`\ifincsname` true), the way LaTeX reads a file name: `\set@curr@file`
/// (latex.ltx) expands `\input`'s argument within `\csname`, so an active
/// character guarded by `\ifincsname` keeps its literal form there
/// (underscore-ltx.sty's `_`, utf8.def's octets).
pub fn expand_as_csname_text<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  CSNAME_DEPTH.set(CSNAME_DEPTH.get() + 1);
  let _csname_scope = CsnameScope;
  do_expand(tokens)
}

/// A file name as latex.ltx reads one (`\set@curr@file`, `\@kernel@make@file@csname`, latex.ltx:19727-19747):
/// `\@firstofone#1` strips the braces of a leading group (`\include{{./x}}` reads `./x.tex`; 2406.05605), then the
/// name is expanded within `\csname` ([`expand_as_csname_text`]) where `\protect` is `\string`, `\escapechar` -1 and `~`
/// itself: `a\_b~c` names `a_b~c` (2610.05112, 2509.02659, 2603.05534).
pub fn expand_as_file_name<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  let mut tokens = tokens.into().unlist();
  if tokens.first().is_some_and(|t| t.group_step() == 1) {
    let mut depth = 0;
    if let Some(close) = tokens.iter().position(|t| {
      depth += t.group_step();
      depth == 0
    }) {
      tokens.remove(close);
      tokens.remove(0);
    }
  }
  if !tokens.iter().any(Token::is_active_or_cs) {
    return expand_as_csname_text(tokens);
  }
  push_frame();
  let name = expand_under_file_name_meanings(tokens);
  pop_frame()?;
  name
}

fn expand_under_file_name_meanings(tokens: Vec<Token>) -> Result<Tokens> {
  let local = Some(Scope::Local);
  let_i(&T_CS!("\\protect"), &T_CS!("\\string"), local);
  let_i(&T_ACTIVE!('~'), &T_OTHER!("~"), local);
  assign_register("\\escapechar", Number::new(-1).into(), local, Vec::new())?;
  // (`\_` is robust in LaTeX, latex.ltx:10088, and a primitive here)
  let underscore = T_CS!("\\_");
  let name = expand_as_csname_text(tokens)?.unlist();
  let plain = |t| if t == underscore { T_OTHER!("_") } else { t };
  Ok(Tokens::new(name.into_iter().map(plain).collect()))
}

/// Reads a name to `\endcsname`, for `\csname` and e-TeX's `\ifcsname` alike (Perl Gullet.pm `readCSName`): both
/// read with `get_x_token` until a non-character token, then complain unless it is `\endcsname` (tex.web §372-373,
/// pdftex.web `if_cs_code`).
pub fn read_cs_name() -> Result<Token> {
  CSNAME_DEPTH.set(CSNAME_DEPTH.get() + 1);
  let _csname_scope = CsnameScope;
  // TeX does NOT store the csname with the leading `\`, BUT stores active chars with a flag
  // However, so long as the Mouth's CS and \string properly respect \escapechar, all's well!

  // Safety bound: a real CS name fits in well under 256 chars. We've seen
  // pathological cases (lipsum.sty with malformed \cs_set_nopar:Npe expansion,
  // or expl3 raw-load before \endcsname is bound) where `\csname` reads
  // thousands of tokens accumulating into `cs`, eventually OOMing the
  // `read_x_token` pushback Vec. Cap at 4096 bytes — beyond that there's no
  // legitimate CS name, just a runaway. Emit one clear error and break.
  const MAX_CS_NAME_BYTES: usize = 4096;
  // A nested `\csname` (read while expanding this one's name) takes an empty buffer.
  let mut cs = CS_NAME_BUFFER.with(|buffer| buffer.take());
  cs.clear();
  cs.push('\\');
  // keep newlines from having \n inside!
  while let Some(token) = read_x_token(Some(true), false, None)? {
    if token.defined_as(&TOKEN_ENDCSNAME) {
      break;
    }
    // tex.web §370: an undefined control sequence inside `\csname…\endcsname`
    // is reported by `expand` and DISCARDED — the name scan continues. The
    // `read_x_token` above just returned it (`generate_error_stub`, error
    // emitted), so without this check it read as a non-expandable
    // token and took the §373 `back_error` path, ending the name early and
    // leaving the real `\endcsname` stray ("Extra \endcsname" ×1693 lines /
    // 65 manuals: babel's `\csname l@\beamer@torinoth@language\endcsname`
    // in beamer2thesis, gckanbun's pgf arrow declarations …). Perl consumes
    // the `\endcsname` but also emits a second error; pdflatex emits one.
    // A stub `\noexpand`ed after its first use comes plain, so it too is discarded here (pdflatex: "Missing
    // \endcsname", row CSNAMENOEXPUNDEF); a `\noexpand`ed undefined one comes as its marker and ends the name below.
    if token.get_catcode() == Catcode::CS && is_error_stub(&token) {
      continue;
    }
    if cs.len() > MAX_CS_NAME_BYTES {
      Error!(
        "runaway",
        "csname",
        format!(
          "CS-name read exceeded {MAX_CS_NAME_BYTES} bytes; aborting at partial cs: {:?}",
          // Truncate by CHARS, not bytes — a byte slice at 200 can split a
          // multi-byte UTF-8 char (e.g. 'ä') and panic. Witness 2601.03403.
          cs.chars().take(200).collect::<String>()
        )
      );
      break;
    }
    match token.get_catcode() {
      Catcode::CS => {
        // Soft-substitute the underlying char for a character-equivalent CS
        // token in the \csname stream — a documented divergence from Knuth TeX
        // (tex.web L7745-7758 hard-errors "Missing \endcsname inserted" for any
        // CS that isn't \endcsname). Our expansion pipeline surfaces PA-aliased
        // `Stored::Token` CSes (expl3 `\exp_stop_f:` = frozen space, `\lx@NBSP`
        // from CLUSTER-NBSP) into the csname stream where real TeX wouldn't reach
        // this state; erroring like Knuth would break real expl3/mhchem/glossaries
        // loads, so we substitute the char the author meant. Witnesses: `\lx@NBSP`
        // (CLUSTER-NBSP, 18 papers; `~`→U+00A0 in `\csname r@LABEL\endcsname`),
        // `\exp_stop_f:` (mhchem raw-load). The `\lx@NBSP` carve-out below stays
        // for clarity; the general `Stored::Token` case handles the rest uniformly.
        let is_applyaccent = token.text == crate::pin!("\\lx@applyaccent");
        // Well-known `\text…` primitives that map to a single char in real
        // pdflatex's csname-stream interpretation. The `DefPrimitive!(name,
        // "char")` body is a closure that wraps a Tbox — not statically
        // inspectable from here — so we maintain an explicit table for the
        // canonical set. Witnesses (stage-1..3 of 100k warning corpus):
        //   \\textquoteright surfacing in `\twemoji flag: Côte d` cluster
        //   (≥4 papers across 2603.08303, 2604.13899, 2604.17338, 2604.20621).
        let soft_char: Option<char> = token.with_str(|cs_str| match cs_str {
          "\\lx@NBSP" | "\\lx@nobreakspace" | "\\nobreakspace" => Some('\u{00A0}'),
          "\\textquoteright" => Some('\u{2019}'),
          "\\textquoteleft" => Some('\u{2018}'),
          "\\textquotedblright" => Some('\u{201D}'),
          "\\textquotedblleft" => Some('\u{201C}'),
          "\\textquotedbl" => Some('"'),
          "\\textemdash" => Some('\u{2014}'),
          "\\textendash" => Some('\u{2013}'),
          "\\textbackslash" => Some('\u{005C}'),
          "\\textbar" => Some('|'),
          "\\textbraceleft" => Some('{'),
          "\\textbraceright" => Some('}'),
          "\\textless" => Some('<'),
          "\\textgreater" => Some('>'),
          "\\textdollar" => Some('$'),
          "\\textasciigrave" => Some('`'),
          "\\textasciicircum" => Some('^'),
          "\\textasciitilde" => Some('~'),
          "\\textunderscore" => Some('_'),
          "\\textasteriskcentered" => Some('*'),
          // NFSS encoding-specific glyph CS names (`\<encoding>\<glyph>`)
          // built by \DeclareTextSymbol for the i/j dotless letters. These
          // surface when a paper composes `\'\i` style accented chars
          // that travel through `\lx@applyaccent` and a downstream
          // encoding-specific dispatcher. Substitute the dotless glyph
          // (U+0131 / U+0237) so the constructed csname carries the
          // character the author meant.
          // Witnesses: arXiv:2603.22193, 2603.23433, 2604.20621 (twemoji
          // São Tomé & Príncipe / St. Barthélemy / Côte d'Ivoire cluster).
          "\\T1\\i" | "\\OT1\\i" | "\\LY1\\i" => Some('\u{0131}'),
          "\\T1\\j" | "\\OT1\\j" | "\\LY1\\j" => Some('\u{0237}'),
          _ => None,
        });
        if let Some(c) = soft_char {
          cs.push(c);
        } else if is_applyaccent {
          // Accent macros (`\'`, `\"`, `\^`, …) expand to
          // `\lx@applyaccent <accent> <combining> <standalone> {<letter>}`
          // (tex_character.rs::accent_def). pdflatex's `\csname` skips the
          // accented char (the accent runs in the gullet); ours is a stomach
          // `DefPrimitive`, so a literal `\lx@applyaccent` surfaces in the csname
          // stream and aborts the read (witnesses: twemoji.sty, arXiv:2603.22193 /
          // 2603.23433). Faithful fix: peek the 4 args, append the standalone char
          // (arg 3, T_OTHER!) to the name, discard the rest — mirrors the
          // implicit-character substitution above.
          let _accent = read_x_token(Some(true), false, None)?;
          let _combiner = read_x_token(Some(true), false, None)?;
          let standalone = read_x_token(Some(true), false, None)?;
          // The 4th arg is a brace group `{<letter>}` — consume the
          // T_BEGIN, then read tokens until matching T_END.
          if let Some(t) = read_x_token(Some(true), false, None)?
            && t.get_catcode() == Catcode::BEGIN
          {
            let mut depth: i32 = 1;
            while depth > 0 {
              match read_x_token(Some(true), false, None)? {
                Some(t2) => match t2.get_catcode() {
                  Catcode::BEGIN => depth += 1,
                  Catcode::END => depth -= 1,
                  _ => {},
                },
                None => break,
              }
            }
          }
          if let Some(c) = standalone {
            c.with_str(|s| cs.push_str(s));
          }
        } else {
          match lookup_meaning(&token) {
            Some(Stored::Token(letted)) => {
              // CS is \let-equivalent to a single token. If that token is
              // a character (LETTER/OTHER/SPACE), append its string repr
              // to the constructed csname — mirrors real TeX's behaviour
              // of substituting the let-target into the csname stream.
              // Non-character lets (Catcode::CS, MATH, etc.) fall through
              // to the error branches below.
              let target_cc = letted.get_catcode();
              if matches!(target_cc, Catcode::LETTER | Catcode::OTHER | Catcode::SPACE) {
                if target_cc == Catcode::SPACE {
                  cs.push(' ');
                } else {
                  letted.with_str(|s| cs.push_str(s));
                }
              } else {
                if *CSNAME_TRACE {
                  csname_trace_lookahead("let", &cs, &token)?;
                }
                let message = s!(
                  "The control sequence {:?} should not appear between \\csname and \\endcsname (partial cs so far: {:?})",
                  token,
                  cs
                );
                Error!("unexpected", token, message);
                // tex.web §373 `back_error`: "Missing \endcsname inserted" —
                // the csname ENDS here and the offending token is re-read
                // AFTER the constructed CS. Swallowing it instead lost every
                // token up to the real `\endcsname` (tikzpingus-doc:
                // `\csname foo\relax bar\endcsname` must typeset "bar").
                unread_one(token);
                break;
              }
            },
            _ => {
              // A `\noexpand`ed token is named, and read again, as its plain self (tex.web §358 `cur_cs`, §325
              // `back_input` of `cur_tok`): `\ifcsname\noexpand\foo\endcsname` expands `\foo` after the error. An
              // undefined one too ends the name ("Missing \endcsname"); the re-read reports it undefined.
              let shadowed = token.noexpand_shadowed();
              let noexpanded = shadowed.is_some();
              let token = shadowed.unwrap_or(token);
              if noexpanded || lookup_definition(&token)?.is_some() {
                if *CSNAME_TRACE {
                  csname_trace_lookahead("def", &cs, &token)?;
                }
                let message = s!(
                  "The control sequence {:?} should not appear between \\csname and \\endcsname (partial cs so far: {:?})",
                  token,
                  cs
                );
                Error!("unexpected", token, message);
              } else {
                let message = s!("The token {:?} is not defined", token);
                Error!("undefined", token, message);
              }
              // §373 back_error recovery, as above.
              unread_one(token);
              break;
            },
          }
        }
      },
      Catcode::SPACE => cs.push(' '), // Keep newlines from having \n!
      _ => {
        token.with_str(|s| cs.push_str(s));
      },
    };
  }
  // K10: under the pdfTeX byte mouth a name has two spellings — the bytes
  // (`\csname\string\color@#1\endcsname` from a detokenized key, tikz's
  // colour probe) and the characters the octet readers emit (the binding's
  // `\definecolor` name) — which pdfTeX never distinguishes. One spelling
  // per name: the decoded one (`mouth::decode_byte_mouth_runs`).
  let token = match crate::mouth::decode_byte_mouth_runs(&cs) {
    std::borrow::Cow::Borrowed(name) => T_CS!(name),
    std::borrow::Cow::Owned(decoded) => T_CS!(decoded),
  };
  CS_NAME_BUFFER.with(|buffer| buffer.set(cs));
  Ok(token)
}

thread_local! {
  /// The buffer [`read_cs_name`] spells a name in, kept across `\csname`s. `ManuallyDrop`: no TLS
  /// destructor to register or check on this hot path; the buffer goes with the thread, as the roots do.
  static CS_NAME_BUFFER: std::mem::ManuallyDrop<Cell<String>> =
    const { std::mem::ManuallyDrop::new(Cell::new(String::new())) };
}

/// reads and discards tokens, until it encounters a conditional, if any.
/// Perl: skipConditionalBody inner loop (Conditional.pm L127-133) reads tokens directly
/// from pushback/mouth (NOT through readToken) and manually tracks
/// `$LaTeXML::ALIGN_STATE` for `{` and `}`. This loop does not call `read_token` either:
/// its expansion and comment handling belong to digestion, and calling it from
/// here once let pmatrix's `&` get treated as the OUTER alignment's
/// column-end during `\ifx.#1.\else…\fi` skip when `#1` contains
/// `\begin{pmatrix}…&…\end{pmatrix}`. (REG-2 / math-ph0501074: the 9-line
/// `\nonumber+\lefteqn+\pmatrix` repro.) It does take a column end at a zero count
/// for the cell's end, as tex.web's `pass_text` does through `get_next` (§342) and
/// Perl does not (KNOWN_PERL_ERRORS #1183).
pub fn read_next_conditional() -> Result<Option<(Token, ConditionalType)>> {
  read_next_conditional_in(&mut SkipInput::Live)
}

/// [`read_next_conditional`] from `input`: the gullet's own input, or a copy of it in a dry run. One loop, so the dry
/// run of [`input_closes_conditional`] meets what the skip would: the same braces, column ends and v-parts.
pub fn read_next_conditional_in(input: &mut SkipInput) -> Result<Option<(Token, ConditionalType)>> {
  loop {
    // The FOURTH reader loop over the combined checked read (the `\else`/`\fi`
    // skipper — it must not delegate to read_token, whose alignment trigger
    // misfires during conditional-skip; see the fn doc). It still needs the
    // resource/cycle checkpoints: a skip over a pathologically large stream
    // must count progress and remain loop-detectable like every other read
    // path (PR #249 review P2-9).
    let token = match input {
      SkipInput::Live => match read_internal_token_checked(CommentSink::Pending)? {
        CheckedRead::Tok(token) => token,
        CheckedRead::NoRuntime => return Ok(None),
        // The current mouth is exhausted: the skip ENDS here, like Perl's
        // `skipConditionalBody` (Core/Definition/Conditional.pm:127), which
        // reads `$$gullet{mouth}->readToken()` — the current mouth only —
        // and reports "conditional fell off end". Only `read_x_token`'s
        // normal reading crosses an input boundary (Perl `readXToken`,
        // Gullet.pm:393); `read_token` (above) does not either. Crossing here
        // let an `\ifX` left open by an `\input`ed preamble file devour the
        // PARENT file's `\begin{document}` through EOF — a 39-byte output
        // with no root (thesis-sample; RUST-ONLY, Perl keeps the body). Guard
        // `conditional_skip_stops_at_the_input_file_boundary`.
        CheckedRead::Exhausted => return Ok(None),
      },
      SkipInput::Dry(dry) => match dry.read_token() {
        Some(token) => token,
        None => return Ok(None),
      },
    };
    let cc = token.get_catcode();
    // Perl L128-130: manual ALIGN_STATE tracking for `{` / `}` (avoids
    // the trigger check that read_token applies).
    let count = match input {
      SkipInput::Live => {
        match cc {
          Catcode::BEGIN => increment_align_group_count(),
          Catcode::END => decrement_align_group_count(),
          _ => {},
        }
        align_group_count()
      },
      SkipInput::Dry(dry) => {
        if !dry.count_brace(cc) {
          return Ok(None);
        }
        dry.count
      },
    };
    // tex.web §342: `pass_text` reads through `get_next`, so a tab or `\cr` met at align_state 0 while a false
    // branch is skipped ends the cell all the same: the column's v-part goes in ahead of it (§789,
    // `handle_template` raises the count to 1000000) and the skip reads on through it, where its `\fi` can end
    // the skip — the hide-column template `>{\iffalse}c<{\fi}` (witness 1504.08100). A column end inside a brace
    // group of the skipped text is at a nonzero count and is skipped, as the pmatrix `&` above is. The hidden
    // ends (`\lx@hidden@cr`, `\lx@hidden@align`) stand for LaTeX's `\\` and amsmath's tabs, whose `\cr` or `&`
    // TeX reaches only by expansion, behind `\relax\iffalse{\fi` (latex.ltx `\@arraycr`), so a skip passes
    // them (`\ifnum1<\nb\\\hline\fi`, tabularcalc.sty:428). Guard
    // `perfect_kernel_batch80a::a_false_conditional_in_a_template_ends_at_its_v_part`.
    if count == 0
      && has_reading_alignment()
      && let Some((_, atype, false)) = is_column_end(&token)
      && let Some(reading_alignment) = get_reading_alignment()
      && let DigestedData::Alignment(data) = reading_alignment.data()
    {
      match input {
        SkipInput::Live => handle_template(data.borrow_mut(), token, atype, false)?,
        SkipInput::Dry(dry) => {
          // (only `handle_template` holds the alignment across a read, its hidden `\cr`'s unexpanded argument)
          let Ok(alignment) = data.try_borrow() else {
            debug_assert!(
              false,
              "a dry skip met a column end while its alignment is borrowed"
            );
            return Ok(None);
          };
          dry.count = 1_000_000;
          dry.unread(column_end_tokens(&alignment, token, atype, None));
        },
      }
      continue;
    }
    if cc.is_active_or_cs() {
      let cond_type = match input {
        SkipInput::Live => lookup_conditional(&token),
        // `name` is `\iffalse` when the skip meets it again. Another undefined `\if…` counts from the input; in a
        // balanced text it is only noted (`input_closes_conditional`).
        SkipInput::Dry(dry) => lookup_conditional(&token).or_else(|| {
          if token == dry.name {
            return Some(ConditionalType::If);
          }
          let undefined = undefined_if_name(&token);
          if dry.depth.is_none() {
            return undefined;
          }
          dry.met_undefined |= undefined.is_some();
          None
        }),
      };
      if let Some(cond_type) = cond_type {
        return Ok(Some((token, cond_type)));
      }
    }
  }
}

/// An undefined name spelled `\if…`, which [`crate::state::generate_error_stub`] would make a conditional (Perl
/// `generateErrorStub`, State.pm:537), as the dry skip counts it ([`read_next_conditional_in`]), after its Error too.
fn undefined_if_name(token: &Token) -> Option<ConditionalType> {
  let undefined_if = token.with_cs_name(|cs| cs.starts_with("\\if")) && !has_meaning(token);
  undefined_if.then_some(ConditionalType::If)
}

/// The input a conditional's skip reads ([`read_next_conditional_in`]).
pub enum SkipInput<'a> {
  /// The gullet's own, read and consumed.
  Live,
  /// A copy, read by a dry run.
  Dry(&'a mut DryInput),
}

/// The most tokens a dry run reads before it stops undecided.
const DRY_SKIP_BUDGET: usize = 1 << 22;
/// A dry run checks the conversion's deadline every this many tokens + 1.
const DRY_SKIP_DEADLINE_MASK: usize = (1 << 12) - 1;

/// A copy of the input, read as `read_internal_token_full` reads it and nothing in the gullet touched: the
/// pushback, then the current mouth ([`Mouth::copy_for_a_rollback`]), then a pending `\everyeof` once; with its own
/// brace count, the alignment's at the start. It ends early, undecided, at its budget, the deadline, the end of a
/// balanced text, or a borrowed alignment.
pub struct DryInput {
  /// The undefined `\if…` the dry run asks about.
  name:          Token,
  /// In a balanced text: whether it met another undefined `\if…`, which it does not count.
  met_undefined: bool,
  pushback:      Vec<Token>,
  mouth:         Mouth,
  everyeof:      bool,
  count:         i32,
  /// In a balanced text (`\edef`, `\write`): the braces opened since the start. A `}` past them ends the text.
  depth:         Option<usize>,
  reads:         usize,
  /// The budget or the deadline stopped the read, not the input's end.
  undecided:     bool,
}

impl DryInput {
  /// The input as it stands; `None` with no input in reading.
  fn new(name: Token, in_balanced_text: bool) -> Option<DryInput> {
    let count = align_group_count();
    let mut g = gullet_mut!();
    let rt = g.runtime.as_mut()?;
    Some(DryInput {
      name,
      met_undefined: false,
      pushback: rt.pushback.clone(),
      mouth: rt.mouth.copy_for_a_rollback(),
      everyeof: rt.insert_everyeof && !rt.eof_seen,
      count,
      depth: in_balanced_text.then_some(0),
      reads: 0,
      undecided: false,
    })
  }

  fn read_token(&mut self) -> Option<Token> {
    loop {
      self.reads += 1;
      if self.reads > DRY_SKIP_BUDGET
        || (self.reads & DRY_SKIP_DEADLINE_MASK == 0
          && crate::stomach::conversion_deadline_passed())
      {
        self.undecided = true;
        return None;
      }
      let token = match self.pushback.pop().or_else(|| self.mouth.read_token()) {
        Some(token) => token,
        None if self.everyeof => {
          self.everyeof = false;
          if let Some(RegisterValue::Tokens(eof_toks)) = internal_register_value("\\everyeof") {
            self.pushback.extend(eof_toks.unlist().into_iter().rev());
          }
          continue;
        },
        None => return None,
      };
      match token.get_catcode() {
        Catcode::COMMENT => {},
        Catcode::MARKER => {
          if let Some(count) = marker_effect(&token) {
            self.count = count;
          }
        },
        _ => return Some(token),
      }
    }
  }

  /// Counts a brace as the skip does; false at a `}` that ends the balanced text.
  fn count_brace(&mut self, cc: Catcode) -> bool {
    match cc {
      Catcode::BEGIN => {
        self.count += 1;
        self.depth = self.depth.map(|d| d + 1);
      },
      Catcode::END => {
        if self.depth == Some(0) {
          return false;
        }
        self.count -= 1;
        self.depth = self.depth.map(|d| d - 1);
      },
      _ => {},
    }
    true
  }

  /// [`unread_vec`] on the copy, its braces retracted from the count as `unread_vec` retracts them.
  fn unread(&mut self, tokens: Vec<Token>) {
    for token in tokens.into_iter().rev() {
      match token.get_catcode() {
        Catcode::BEGIN => self.count -= 1,
        Catcode::END => self.count += 1,
        _ => {},
      }
      self.pushback.push(token);
    }
  }
}

/// Whether the input just read from closes a false conditional opened here: a dry run of its skip
/// ([`crate::definition::conditional::skip_conditional_to`]) over a copy of the input ([`DryInput`]) finds the `\else`
/// or `\fi` that would end it, with nothing consumed and no diagnostic raised (tex.web §494 `pass_text`; the skip
/// stops at its mouth's end, as Perl's does). The dry run counts `name` as a conditional and, read from the input,
/// any undefined `\if…`. `in_balanced_text`: the name was met in a balanced text an expansion reads (`\edef`), which
/// the closer must come before the end of, outside any group opened after the name, with no other undefined `\if…`
/// before it (`undefined_if_closed_in_an_edef_beside_another`). Undecided (a budget, the deadline) is open.
/// [`crate::state::stubs_as_conditional`]'s test for an undefined `\ifX`.
pub fn input_closes_conditional(name: Token, in_balanced_text: bool) -> bool {
  let Some(mut dry) = DryInput::new(name, in_balanced_text) else {
    return false;
  };
  let _quiet = IgnoreDiagnosticsScope::new();
  let closed = matches!(
    crate::definition::conditional::skip_conditional_to(-1, &mut SkipInput::Dry(&mut dry)),
    Ok(Some(_))
  );
  // A closer inside a group opened after the name would end the `\iffalse` re-read inside it. One after another
  // undefined `\if…` may be that name's, and TeX gives it to neither (both undefined as the text expands): open.
  closed && dry.depth.is_none_or(|depth| depth == 0) && !dry.met_undefined
}

mod environment_end;
pub use environment_end::environment_end_ahead;

/// What stopped [`delimiter_ahead`]'s search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelimiterAhead {
  /// The delimiter comes, outside any group opened after the search began.
  Found,
  /// A `}` closed a group opened before the search (tex.web §395, "Argument of … has an extra }").
  GroupClosed,
  /// The current mouth ended (tex.web §338, "File ended while scanning use of …").
  InputEnded,
  /// The dry run's budget or the conversion deadline ran out first.
  Undecided,
}

/// Whether [`read_until_token`] of `delim` would find it before the current mouth ends, under the catcodes in force,
/// nothing consumed and no diagnostic raised: first in the pending tokens and the rest of the current line
/// ([`peek_upcoming_tokens`]), then in a dry run over a copy of the input ([`DryInput`]). A delimiter inside a group
/// does not count, as `read_until` reads a group whole, and a `}` closing a group opened before ends the search, as it
/// ends a macro's argument (tex.web §392, §395).
pub fn delimiter_ahead(delim: Token) -> DelimiterAhead {
  /// The delimiter or a closing `}` in `tokens`; `None` when they run out first.
  fn search(tokens: impl Iterator<Item = Token>, delim: Token) -> Option<DelimiterAhead> {
    let mut depth = 0usize;
    for token in tokens {
      if depth == 0 && token == delim {
        return Some(DelimiterAhead::Found);
      }
      match token.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => match depth.checked_sub(1) {
          Some(outer) => depth = outer,
          None => return Some(DelimiterAhead::GroupClosed),
        },
        _ => {},
      }
    }
    None
  }
  const LINE: usize = 4096;
  // The copied mouth decodes its bytes again: its Info/Warning are the real read's (as `input_closes_conditional`).
  let _quiet = IgnoreDiagnosticsScope::new();
  if let Some(stop) = search(peek_upcoming_tokens(0, LINE, LINE), delim) {
    return stop;
  }
  let Some(mut dry) = DryInput::new(delim, false) else {
    return DelimiterAhead::InputEnded;
  };
  match search(std::iter::from_fn(|| dry.read_token()), delim) {
    Some(stop) => stop,
    None if dry.undecided => DelimiterAhead::Undecided,
    None => DelimiterAhead::InputEnded,
  }
}

//**********************************************************************
// Higher-level readers: Read various types of things from the input:
//  tokens, non-expandable tokens, args, Numbers, ...
//**********************************************************************

/// Read and return a "normal" TeX argument
///
/// The next Token or Tokens (if surrounded by braces).
/// `expansion_level` controls expansion as if the argument were read
///  and then expanded in isolation:
///
/// In the case of a single unbraced expandable token,
///  it will **not** read any macro arguments from the following input!
pub fn read_arg(expansion_level: ExpansionLevel) -> Result<Tokens> {
  Ok(read_arg_or_none(expansion_level)?.unwrap_or_default())
}

/// [`read_arg`] for a required parameter of type `spec`: input that ran out is [`note_missing_argument`]'s, and the
/// call runs on the empty argument (Perl's put-back, Parameter.pm:93-97; OD #304).
pub fn read_required_arg(expansion_level: ExpansionLevel, spec: &str) -> Result<Tokens> {
  match read_arg_or_none(expansion_level)? {
    Some(arg) => Ok(arg),
    None => {
      note_missing_argument(spec, spec)?;
      Ok(Tokens::default())
    },
  }
}

/// [`read_arg`], or `None` when the input ran out before the argument (Perl `readArg`'s undef, Gullet.pm:735).
pub fn read_arg_or_none(expansion_level: ExpansionLevel) -> Result<Option<Tokens>> {
  match read_non_space()? {
    None => {
      // `\foo` as a file's last token, `\foo` taking an argument: a runaway
      // argument (tex.web §392), which abandons the call.
      Ok(argument_ran_off_a_file()?.then(Tokens::default))
    },
    // An undelimited argument that is `\par` ends a non-`\long` macro's call (tex.web §392).
    Some(token) if is_par_ending_argument(&token) => {
      abandon_argument_at_par(token, false);
      Ok(Some(Tokens!()))
    },
    // A `}` is no undelimited macro argument (tex.web §395; Perl's readArg takes it, Gullet.pm:732), and the `\par`
    // inserted for it ends the call. Witness 1012.2852.
    Some(token) if is_extra_brace_in_argument(&token) => {
      if brace_ends_bib_argument(token) {
        return Ok(Some(Tokens!()));
      }
      abandon_argument_at_par(insert_par_at_extra_brace(token)?, true);
      Ok(Some(Tokens!()))
    },
    Some(token) => {
      // Perl: $$token[1] == CC_BEGIN — checks actual catcode, NOT defined_as.
      // \bgroup (catcode CS) does NOT match here; only literal { does.
      if token.get_catcode() == Catcode::BEGIN {
        read_balanced(expansion_level, false, false).map(Some)
      } else if matches!(expansion_level, ExpansionLevel::Off) {
        // A `\noexpand`'d token captured as an (undelimited) macro argument
        // reverts to its plain shadowed identity — faithful to TeX, where the
        // `no_expand_flag` is transient and never stored in the captured arg
        // (`#1` is `cur_cs`, the plain token). This lets `\ifx\X#1` match (xint's
        // `\def\XINTfstop{\noexpand\XINTfstop}` f-stop, witness 1804.01117).
        // `\let`/`\ifx` of the LIVE token read via `read_token` (the `Token`
        // param), NOT here, so their relax-meaning capture is unaffected.
        Ok(Some(Tokens!(token.noexpand_shadowed().unwrap_or(token))))
      } else {
        // Perl Gullet.pm `readArg`:
        //   return $self->readingFromMouth(Tokens(T_BEGIN, $token, T_END), sub {
        //       readBalanced($self, $expanded, 0, 1); });
        // Use an isolated mouth so leftover tokens (e.g. an extra `}` when
        // `$token` itself happens to be T_END) cannot leak back into the
        // caller's stream. `unread_vec` here would pollute the parent mouth.
        let synth = Tokens::new(vec![T_BEGIN!(), token, T_END!()]);
        reading_from_mouth(Mouth::default(), move || -> Result<Tokens> {
          unread(synth);
          read_balanced(expansion_level, false, true)
        })
        .map(Some)
      }
    },
  }
}
/// Read and return a LaTeX optional argument
///
/// returns `default` if there is no '[', otherwise the contents of the array.
/// Note that this returns an empty array if `[]` is present,
/// i.e. `[contents]` in TeX will lead to `Tokens(contents)`, otherwise returns `None`
pub fn read_optional(default: Option<Tokens>) -> Result<Option<Tokens>> {
  read_optional_delimited(T_OTHER!("["), T_OTHER!("]"), default)
}

/// The rest of an xparse `o`/`O{}`/`r[]`/`D<>` argument whose `open` was just read: up to the matching `close`, nested
/// pairs and braced groups kept whole, as ltcmd's delimited grab nests them (LaTeX's `\@ifnextchar[` stops at the first).
pub fn read_delimited_balanced(open: &Token, close: &Token) -> Result<Tokens> {
  Ok(read_delimited_balanced_in(open, close, false)?.0)
}

/// [`read_delimited_balanced`]; `as_argument`: read as TeX reads a macro's delimited argument at the caller's
/// [`ScannerStatus::Matching`] (tex.web §392-399): a `\par` or a `}` ([`insert_par_at_extra_brace`]) ends the call,
/// as a file's end does ([`argument_runaway`]). Whether the `close` was met.
fn read_delimited_balanced_in(
  open: &Token,
  close: &Token,
  as_argument: bool,
) -> Result<(Tokens, bool)> {
  let mut depth = 0i32;
  let mut toks: Vec<Token> = Vec::new();
  let mut inserted: Option<Token> = None;
  loop {
    let was_inserted = inserted.is_some();
    let Some(tok) = inserted
      .take()
      .map_or_else(read_token, |par| Ok(Some(par)))?
    else {
      if as_argument {
        argument_ran_off_a_file()?;
      }
      return Ok((Tokens::new(toks), false));
    };
    if tok == *close {
      if depth == 0 {
        return Ok((Tokens::new(toks), true));
      }
      depth -= 1;
    } else if as_argument && is_par_ending_argument(&tok) {
      abandon_argument_at_par(tok, was_inserted);
      return Ok((Tokens::new(toks), false));
    } else if as_argument && is_extra_brace_in_argument(&tok) {
      if brace_ends_bib_argument(tok) {
        return Ok((Tokens::new(toks), true));
      }
      inserted = Some(insert_par_at_extra_brace(tok)?);
      continue;
    } else if tok == *open {
      depth += 1;
    } else if tok.get_catcode() == Catcode::BEGIN {
      toks.push(tok);
      toks.extend(read_balanced(ExpansionLevel::Off, false, false)?.unlist());
      if as_argument && argument_runaway() {
        return Ok((Tokens::new(toks), false));
      }
      toks.push(T_END!());
      continue;
    }
    toks.push(tok);
  }
}

/// ltcmd's `\__cmd_peek_nonspace_remove:NTF` (latex.ltx:4475-4482): whether the next token past spaces means
/// `target`, peeked unexpanded; if so it goes with the spaces, else one explicit space per space taken goes back.
pub fn peek_nonspace_remove(target: &Token) -> Result<bool> {
  let _tabs = SuppressedTabMarks::for_argument_scan();
  let space = T_SPACE!();
  let mut spaces = 0;
  while let Some(token) = read_token()? {
    if token.defined_as(&space) {
      spaces += 1;
      continue;
    }
    if token.defined_as(target) {
      return Ok(true);
    }
    unread_one(token);
    break;
  }
  for _ in 0..spaces {
    unread_one(space);
  }
  Ok(false)
}

/// ltcmd's `s` argument (`\__cmd_grab_t:w`, latex.ltx:3816): a `*` past spaces.
pub fn read_ltcmd_star() -> Result<bool> { peek_nonspace_remove(&T_OTHER!("*")) }

/// ltcmd's `o` argument (`\__cmd_grab_D_aux:NNnNN`, latex.ltx:3594-3651) of the command `cs`: `[…]` past spaces, to
/// the matching explicit `]` ([`read_delimited_balanced`]), one brace pair around the whole of it stripped; `Some(None)`
/// when absent. Read as the non-`\long` delimited macro ltcmd grabs it with (`\cs_set_protected_nopar:Npn`): a `\par`,
/// a `}` or a file's end in it ends the call, `None`, with TeX's Error naming `cs` (tex.web §395-396, §338).
pub fn read_ltcmd_optional(cs: Token) -> Result<Option<Option<Tokens>>> {
  read_ltcmd_optional_in(cs, false)
}

/// [`read_ltcmd_optional`], keeping a runaway's text past TeX's Error: up to its first `]` it is the argument and the
/// rest is read again, or with no `]` the whole of it is, after the `[` (physics' `\exp[x\in[0,1[\,]`, a half-open
/// interval inside the argument), without the `\par` TeX inserts at an extra `}`. `None` when no argument is read.
pub fn read_ltcmd_optional_keeping_runaway(cs: Token) -> Result<Option<Tokens>> {
  Ok(read_ltcmd_optional_in(cs, true)?.flatten())
}

fn read_ltcmd_optional_in(cs: Token, keep_runaway: bool) -> Result<Option<Option<Tokens>>> {
  let open = T_OTHER!("[");
  let close = T_OTHER!("]");
  if !peek_nonspace_remove(&open)? {
    return Ok(Some(None));
  }
  let _tabs = SuppressedTabMarks::for_argument_scan();
  let matching = set_scanner_status_checking_par(ScannerStatus::Matching, Some(cs), true);
  let (arg, closed) = read_delimited_balanced_in(&open, &close, true)?;
  let runaway = match matching.end_taking_runaway_argument() {
    Some(runaway) => Some(runaway),
    // (the end of all input, where no file encloses the read)
    None if !closed => Some(Runaway::TrueEnd { first: true }),
    None => None,
  };
  if let Some(runaway) = runaway {
    let inserted_par = matches!(runaway, Runaway::Paragraph { inserted: true, .. });
    abandon_runaway_call(cs, false, true, runaway)?;
    if !keep_runaway {
      return Ok(None);
    }
    // The `\par` TeX inserted at an extra `}` (§395) is not the input's: it goes, so the text read again meets the
    // `}` as written; a `\par` from the input stays, after it.
    if inserted_par {
      read_token()?;
    }
    let v = arg.unlist();
    let mut depth = 0;
    let first_close = v.iter().position(|t| {
      depth += t.group_step();
      depth == 0 && *t == close
    });
    return Ok(Some(match first_close {
      Some(at) => {
        unread(Tokens::new(v[at + 1..].to_vec()));
        Some(Tokens::new(v[..at].to_vec()))
      },
      None => {
        unread(Tokens::new(v));
        unread_one(open);
        None
      },
    }));
  }
  let v = arg.unlist_ref();
  // (one group: its first brace closes at the last token)
  let mut depth = 0;
  let one_group = v.len() >= 2
    && v.iter().enumerate().all(|(i, t)| {
      depth += t.group_step();
      depth > 0 || i + 1 == v.len()
    });
  Ok(Some(Some(if one_group {
    Tokens::new(v[1..v.len() - 1].to_vec())
  } else {
    arg
  })))
}

/// The angle-bracket twin of [`read_optional`].
///
/// Perl `beamer.cls.ltxml` L50-57 `readBeamerAngled` (backing its
/// `BeamerAngled` / `OptionalBeamerAngled` parameter types) does exactly this.
/// The angle-bracket optional is not beamer-specific — apacite spells its
/// citation pre-note that way (`\cite<see>[p.5]{key}`, apacite.sty L313
/// `\def\@cite<#1>`), so it lives here beside `read_optional`.
pub fn read_optional_angled(default: Option<Tokens>) -> Result<Option<Tokens>> {
  read_optional_delimited(T_OTHER!("<"), T_OTHER!(">"), default)
}

/// Shared core of [`read_optional`] / [`read_optional_angled`]: if the next
/// non-space token is the `open` delimiter, read up to (and consuming) `close`;
/// otherwise unread the token and yield `default`.
///
/// The peek/unread contract is the whole point, and is why an optional
/// delimited argument must NOT be spelled `OptionalMatch:x OptionalUntil:y`:
/// `Until` never checks for the OPENING delimiter, so when the argument is
/// absent it scans to the next `y` ANYWHERE downstream (`\citeA{Smith} and
/// $a > b$` swallows the cite and the math, yielding the key `b`).
fn read_optional_delimited(
  open: Token,
  close: Token,
  default: Option<Tokens>,
) -> Result<Option<Tokens>> {
  match read_non_space()? {
    None => Ok(None),
    // `Token`'s `PartialEq` compares catcode + text (and deliberately NOT the
    // token-locators origin handle), so this is the catcode-and-symbol match
    // the delimiters need.
    Some(t) => {
      if t == open {
        // Optional-content EOF degrades to empty (prior behavior): the
        // Missing-argument discipline belongs to REQUIRED Until params.
        if scanner_status() == ScannerStatus::Matching {
          return Ok(Some(read_until(&Tokens!(close))?.unwrap_or_default()));
        }
        // LaTeX reads it as a macro's `[#1]` (latex.ltx `\@testopt`, `\def\@makebox[#1]`), the peek above at the
        // caller's status (`\futurelet`): an unmatched `}` or a file's end abandons the call (tex.web §392-396, §338).
        // No `\par` check: a blank line in the brackets stays text. Witness 2304.05394.
        let cs = get_current_token();
        let matching = set_scanner_status(ScannerStatus::Matching, cs);
        let arg = read_until(&Tokens!(close));
        let runaway = matching.end_taking_runaway_argument();
        let arg = arg?;
        let Some(runaway) = runaway else {
          return Ok(Some(arg.unwrap_or_default()));
        };
        abandon_runaway_call(cs.unwrap_or(T_CS!("\\relax")), false, false, runaway)?;
        abandon_current_call();
        Ok(default)
      } else {
        unread_one(t);
        Ok(default)
      }
    },
  }
}

/// `<filler> = <optional spaces> | <filler>\relax<optional spaces>`
///
/// TeX Book p.276 "`<left brace>` can be implicit", and experimentation, indicate Expansion!!!
pub fn skip_filler() -> Result<()> {
  while let Some(tok) = read_x_non_space()? {
    if !tok.defined_as(&TOKEN_RELAX) {
      unread_one(tok);
      break;
    }
  }
  Ok(())
}

pub fn if_next(token: Token) -> Result<bool> {
  let mut is_next = false;
  if let Some(tok) = read_token()? {
    is_next = tok == token;
    unread_one(tok);
  }
  Ok(is_next)
}

/// Perl: peekToken — peek at the next token without triggering alignment
/// Sets ALIGN_STATE to 1000000 to suppress alignment template handling (Perl line 331-337)
pub fn peek_token() -> Result<Option<Token>> {
  local_align_group_count(1000000);
  let result = read_token()?;
  if let Some(ref tok) = result {
    unread_one(*tok);
  }
  expire_align_group_count();
  Ok(result)
}

/// Perl: showUnexpected — returns a debug message about the next available token
pub fn show_unexpected() -> String {
  match peek_token() {
    Ok(Some(token)) => {
      let meaning = lookup_meaning(&token)
        .map(|m| format!("{:?}", m))
        .unwrap_or_else(|| "undef".to_string());
      s!("Next token is {} ( == {})", token.stringify(), meaning)
    },
    _ => "Input is empty".to_string(),
  }
}

//**********************************************************************
//  Numbers, Dimensions, Glue
// See TeXBook, Ch.24, pp.269-271.
//**********************************************************************

pub fn read_value(value_type: RegisterType) -> Result<RegisterValue> {
  match value_type {
    RegisterType::Number => Ok(read_number()?.into()),
    RegisterType::Dimension => Ok(read_dimension()?.into()),
    RegisterType::MuDimension => Ok(read_mu_dimension()?.into()),
    RegisterType::Glue => Ok(read_glue()?.into()),
    RegisterType::MuGlue => Ok(read_mu_glue()?.into()),
    RegisterType::Tokens => Ok(read_tokens_value()?.into()),
    RegisterType::Token => {
      // The token registers are the family ones (`\textfont`, `\scriptfont`, `\scriptscriptfont`), whose value TeX
      // reads with tex.web §577 `scan_font_ident`: expanded (`get_x_token`), so a `\csname`, a macro (`\protected`
      // too) or an `\expandafter` reaches the family branch (Perl Gullet.pm:770-775 reads unexpanded but for
      // `\csname`, KNOWN_PERL_ERRORS #1271).
      let token = read_non_blank_non_call()?.unwrap_or(*TOKEN_RELAX);
      // `def_family`: `\textfont9=\textfont1` is family 1's font (Perl took `\textfont` and left the "1" to print,
      // 2511.21986)
      if let Some(defn) = lookup_register_definition(&token)
        && matches!(defn.register_type(), Some(RegisterType::Token))
      {
        let args = defn.read_arguments()?;
        return Ok(defn.value_of(args).unwrap_or_else(|| token.into()));
      }
      Ok(token.into())
    },
    RegisterType::CharDef => Ok(read_number()?.into()),
    RegisterType::Any => Ok(read_arg(ExpansionLevel::Off)?.into()),
  }
}

/// A package-installed resolver for control sequences that yield an *internal
/// dimension* by reading their own argument — e.g. calc.sty's `\widthof{box}`.
/// Given the already-read CS token, it either consumes that CS's argument(s)
/// from the gullet and returns the measured value (`Ok(Some(_))`), or leaves
/// the stream untouched and declines (`Ok(None)`), in which case the caller
/// un-reads the token. Keeps core calc-agnostic: the base dimension reader
/// consults this seam before giving up with "Missing number", so
/// `\makebox[\widthof{X}]` / `\rule{\widthof{X}}{…}` resolve like real LaTeX
/// without `\widthof` having to be a register (which would change its bare
/// digestion). See `calc_sty.rs` / OXIDIZED_DESIGN #115.
pub type InternalDimensionFn = std::rc::Rc<dyn Fn(&Token) -> Result<Option<RegisterValue>>>;

thread_local! {
  static INTERNAL_DIMENSION_FN: RefCell<Option<InternalDimensionFn>> = const { RefCell::new(None) };
}

/// Install the internal-dimension resolver (calc.sty at load time).
pub fn set_internal_dimension_fn(f: InternalDimensionFn) {
  INTERNAL_DIMENSION_FN.with(|c| *c.borrow_mut() = Some(f));
}

/// Consult the installed resolver for `tok`. `Ok(None)` when none is installed,
/// the document has not loaded calc ([`calc_expressions_active`]), or it
/// declines; `tok` is left for the caller to un-read in that case.
fn resolve_internal_dimension(tok: &Token) -> Result<Option<RegisterValue>> {
  if !calc_expressions_active() {
    return Ok(None);
  }
  let f = INTERNAL_DIMENSION_FN.with(|c| c.borrow().clone());
  match f {
    Some(f) => f(tok),
    None => Ok(None),
  }
}

/// A package-installed evaluator for a braced LENGTH argument — calc.sty's
/// expression scanner. latex.ltx hands every user length to `\setlength`
/// (`\@hspace`, `\@imakebox`, `\@rule`, `\@iiiparbox`, `\@iiiminipage`, array's
/// `\@startpbox`: latex.ltx:9425, 16099-16102, 16360-16366, 16249, 16305), and
/// calc redefines `\setlength` to evaluate its whole argument as an expression
/// (calc.sty:86, `\calc@assign@skip` → `\calc@open(#4!`, :51-53). A binding's
/// `{Dimension}`/`{Glue}` argument is that `\setlength` operand, so with calc
/// loaded [`crate::parameter::Parameters::reparse_argument`] evaluates it here:
/// `\makebox[\widthof{ab}+\widthof{cd}]` gets the sum, not the first term. The
/// evaluator reads from the argument's own mouth, leaving unread whatever calc
/// could not parse (after reporting it, as calc.sty:281-284 does).
pub type BracedLengthFn = std::rc::Rc<dyn Fn(RegisterType) -> Result<RegisterValue>>;

thread_local! {
  static BRACED_LENGTH_FN: RefCell<Option<BracedLengthFn>> = const { RefCell::new(None) };
}

/// The State flag calc's binding sets when it loads. The resolvers above are
/// thread-local closures that outlive a document; this per-document flag keeps
/// them from reaching a later document on the same thread that never loaded calc.
const CALC_EXPRESSIONS: &str = "calc_expressions";

/// Install the braced-length evaluator and switch the calc seams on for the
/// current document (calc.sty at load time).
pub fn set_braced_length_fn(f: BracedLengthFn) {
  BRACED_LENGTH_FN.with(|c| *c.borrow_mut() = Some(f));
  assign_value(CALC_EXPRESSIONS, true, Some(Scope::Global));
}

/// Whether the current document loaded calc, whose seams
/// ([`set_internal_dimension_fn`], [`set_braced_length_fn`]) are then in force.
pub fn calc_expressions_active() -> bool { lookup_bool(CALC_EXPRESSIONS) }

/// The braced-length evaluator, when the current document loaded calc.
pub fn braced_length_evaluator() -> Option<BracedLengthFn> {
  if calc_expressions_active() {
    BRACED_LENGTH_FN.with(|c| c.borrow().clone())
  } else {
    None
  }
}

/// What the braced operands of a length operator hold: a text TeX typesets and measures (calc's `\widthof`,
/// calc.sty:124-137), or lengths (`\maxof`, `\ratio`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthOperand {
  Text,
  Lengths,
}

thread_local! {
  static LENGTH_OPERATORS: RefCell<Vec<(Token, LengthOperand)>> =
    const { RefCell::new(Vec::new()) };
}

/// Declare the operators the braced-length evaluator reads ([`set_braced_length_fn`]), each with what its operands hold.
pub fn set_length_operators(operators: Vec<(Token, LengthOperand)>) {
  LENGTH_OPERATORS.with(|c| *c.borrow_mut() = operators);
}

/// What the operands of the length operator `tok` hold, when the current document loaded calc: a second reading of a
/// stated length enters `Lengths` and never a `Text`, which TeX typesets once.
pub fn length_operand(tok: &Token) -> Option<LengthOperand> {
  if !calc_expressions_active() {
    return None;
  }
  LENGTH_OPERATORS.with(|c| {
    c.borrow()
      .iter()
      .find_map(|(operator, operand)| (operator == tok).then_some(*operand))
  })
}

/// Take everything still unread in the CURRENT mouth — its pushback, then the
/// rest of its source — as raw tokens, leaving it exhausted. The enclosing
/// input is untouched. This is how a braced argument hands back what followed
/// the quantity scanned from it ([`crate::parameter::Parameters::reparse_argument`]):
/// TeX leaves that tail in the input (`\setlength#1#2{#1 #2\relax}`,
/// latex.ltx:10253). The tokens count as READ for the alignment brace ledger
/// (as [`read_token`] counts them), so a caller that puts them back uses
/// [`unread_vec`], which retracts them again.
pub fn take_rest_of_mouth() -> Vec<Token> {
  let rest = {
    let mut g = gullet_mut!();
    let Some(runtime) = g.runtime.as_mut() else {
      return Vec::new();
    };
    // The pushback is a stack whose LAST element is read next.
    let mut rest: Vec<Token> = runtime.pushback.drain(..).rev().collect();
    runtime.watch.note_len(0);
    // (a braced argument read to its end leaves nothing: every definer asks)
    if runtime.mouth.has_more_input() {
      rest.extend(runtime.mouth.read_tokens().unlist());
    }
    rest
  };
  let level: i32 = rest
    .iter()
    .map(|token| match token.get_catcode() {
      Catcode::BEGIN => 1,
      Catcode::END => -1,
      _ => 0,
    })
    .sum();
  if level != 0 {
    set_align_group_count(align_group_count() + level);
  }
  rest
}

pub fn read_register_value(value_type: RegisterType) -> Result<Option<RegisterValue>> {
  read_register_value_coerce(value_type, false)
}

/// Read a register value, optionally coercing from a compatible larger type.
/// Perl: readRegisterValue($self, $type, $sign, $coerce)
/// Coercion rules (from Perl %RegisterCoercionTypes):
///   Number    <- Dimension, Glue     (extract raw i64)
///   Dimension <- Glue                (extract skip as Dimension)
///   MuDimension <- MuGlue            (extract skip as MuDimension)
pub fn read_register_value_coerce(
  value_type: RegisterType,
  coerce: bool,
) -> Result<Option<RegisterValue>> {
  match read_x_token(None, false, None)? {
    None => Ok(None),
    Some(token) => match register_value_from(token, value_type, coerce)? {
      Scanned::Value(value) => Ok(value),
      Scanned::Declined(token) => {
        unread_one(token); // Unread
        Ok(None)
      },
    },
  }
}

/// What a token in hand introduces where a quantity is scanned.
enum Scanned<T> {
  /// A quantity of the kind (its tokens read): its value, if it has one.
  Value(Option<T>),
  /// No quantity of the kind: the token, not consumed.
  Declined(Token),
}

/// The register value of `value_type` that `token` (already read with expansion, TeX's
/// `cur_tok`) introduces, or the token back when it introduces none: `scan_int` and
/// `scan_dimen` test the token in hand for each kind of quantity in turn (tex.web §413, §440,
/// §448) instead of putting it back between the tests.
fn register_value_from(
  token: Token,
  value_type: RegisterType,
  coerce: bool,
) -> Result<Scanned<RegisterValue>> {
  match lookup_register_definition(&token) {
    Some(defn) => {
      if let Some(mut register_type) = defn.register_type() {
        if register_type == RegisterType::CharDef {
          // CharDefs treated as numbers here
          register_type = RegisterType::Number;
        }
        if register_type == value_type {
          let args = defn.read_arguments()?;
          let value = defn.value_of(args);
          crate::cycle_guard::note_value(value.as_ref());
          Ok(Scanned::Value(value))
        } else if coerce {
          // Try type coercion per Perl's %RegisterCoercionTypes
          Ok(match coerce_register(value_type, register_type, &defn)? {
            Some(coerced) => {
              crate::cycle_guard::note_value(Some(&coerced));
              Scanned::Value(Some(coerced))
            },
            None => Scanned::Declined(token),
          })
        } else {
          Ok(Scanned::Declined(token))
        }
      } else {
        Ok(Scanned::Declined(token))
      }
    },
    _ => {
      // A math symbol is the `\mathchardef` integer it displaced (tex.web §413 `math_given`): `\number\partial` is
      // 320, and `\edef\partial{\mathchar\number\partial\!}` no longer defines `\partial` as itself (witnesses
      // 1403.2526, 2406.19197). Perl's `readNumber` takes registers only (Gullet.pm:793-820).
      if value_type == RegisterType::Number
        && let Some(code) = crate::definition::math_primitive::math_code_meaning(&token)
      {
        let value = RegisterValue::Number(Number::new(i64::from(code)));
        crate::cycle_guard::note_value(Some(&value));
        return Ok(Scanned::Value(Some(value)));
      }
      // calc.sty seam: `\widthof{box}` &friends yield an internal dimension
      // by reading their own argument. Only in dimension-like contexts
      // (calc errors "not expected here" for a Number). On decline the
      // resolver leaves the stream untouched, so the token is handed back.
      // OXIDIZED_DESIGN #115.
      if value_type != RegisterType::Number
        && let Some(rv) = resolve_internal_dimension(&token)?
      {
        return Ok(Scanned::Value(Some(rv)));
      }
      Ok(Scanned::Declined(token))
    },
  }
}

/// Attempt to coerce a register value from `source_type` to `target_type`.
fn coerce_register(
  target_type: RegisterType,
  source_type: RegisterType,
  defn: &Register,
) -> Result<Option<RegisterValue>> {
  use crate::common::numeric_ops::NumericOps;
  // Perl fix 50f0061d: include self-coercions (Number→Number, etc.)
  // so \number \fam works when \fam is already a Number register
  let can_coerce = matches!(
    (target_type, source_type),
    (RegisterType::Number, RegisterType::Number)
      | (RegisterType::Number, RegisterType::Dimension)
      | (RegisterType::Number, RegisterType::Glue)
      | (RegisterType::Dimension, RegisterType::Dimension)
      | (RegisterType::Dimension, RegisterType::Glue)
      | (RegisterType::MuDimension, RegisterType::MuDimension)
      | (RegisterType::MuDimension, RegisterType::MuGlue)
      | (RegisterType::Glue, RegisterType::Glue)
      | (RegisterType::MuGlue, RegisterType::MuGlue)
  );
  if !can_coerce {
    return Ok(None);
  }
  let args = defn.read_arguments()?;
  if let Some(val) = defn.value_of(args) {
    let raw = match val {
      RegisterValue::Dimension(d) => d.value_of(),
      RegisterValue::Glue(g) => g.value_of(),
      RegisterValue::MuGlue(mg) => mg.value_of(),
      RegisterValue::Number(n) => n.value_of(),
      RegisterValue::MuDimension(md) => md.value_of(),
      _ => return Ok(None),
    };
    let coerced = match target_type {
      RegisterType::Number => RegisterValue::Number(Number::new(raw)),
      RegisterType::Dimension => RegisterValue::Dimension(Dimension::new(raw)),
      RegisterType::MuDimension => RegisterValue::MuDimension(MuDimension::new(raw)),
      _ => return Ok(None),
    };
    Ok(Some(coerced))
  } else {
    Ok(None)
  }
}

/// Match the input against one of the Token or Tokens in @choices; return the matching one or
/// undef.
pub fn read_match(choices: &[&Tokens]) -> Result<Option<Tokens>> {
  for choice in choices {
    let mut to_match: Vec<&Token> = choice.unlist_ref().iter().rev().collect();
    // `matched` accumulates tokens read so far, bounded by `choice.len()`.
    // Pre-size to avoid reallocations on multi-token match attempts.
    let mut matched = Vec::with_capacity(choice.unlist_ref().len());
    while !to_match.is_empty() {
      match read_token()? {
        None => break,
        Some(token) => {
          // Perl: also check smuggled \special_relax token (Gullet.pm line 612)
          let was_last_match = if let Some(&&want) = to_match.last() {
            token == want || special_relax_matches(&token, &want)
          } else {
            false
          };
          matched.push(token);
          if was_last_match {
            to_match.pop();
          } else {
            break;
          }
          // A space in the delimiter matches exactly one space token (tex.web §392:
          // the delimiter tokens are matched one for one). Perl then skips every
          // following space (Gullet.pm:614-617, KNOWN_PERL_ERRORS #222), which eats the
          // space xint's `\XINT_zapsp_b`-style macros leave for the next call: a `\def`
          // prefix delimiter `\B<space>` met by `\B<space><space>X` must leave
          // `<space>X` (pdflatex `| X|`, Perl `|X|`).
        },
      }
    }
    if to_match.is_empty() {
      return Ok(Some((*choice).clone())); // All matched!!!
    } else {
      // Put 'em back and try next — use unread_vec for proper agc adjustment
      unread_vec(matched);
    }
  }
  Ok(None)
}

//======================================================================
// Integer, Number
//======================================================================
// ```
// <number> = <optional signs><unsigned number>
// <unsigned number> = <normal integer> | <coerced integer>
// <coerced integer> = <internal dimen> | <internal glue>
// ```
pub fn read_number() -> Result<Number> {
  let _scan = NumberScan::begin();
  // tex.web §440 scan_int: the signs, then the token after them (cur_tok) is tested in hand for
  // each kind of number, never put back between the tests. A register read without a value
  // consumed its tokens, so the next kind is tried on a fresh token (as Perl's chain of reads).
  let (is_negative, mut hand) = scan_optional_signs()?;
  let s = if is_negative { -1 } else { 1 };
  if let Some(token) = in_hand_or_read(hand.take())? {
    match normal_integer_from(token)? {
      Scanned::Value(Some(n)) => return Ok(if is_negative { n.negate() } else { n }),
      Scanned::Value(None) => {},
      Scanned::Declined(token) => hand = Some(token),
    }
  }
  if let Some(token) = in_hand_or_read(hand.take())? {
    match register_value_from(token, RegisterType::Dimension, false)? {
      Scanned::Value(Some(n)) => return Ok(Number::new(s * Dimension::from(n).value_of())),
      Scanned::Value(None) => {},
      Scanned::Declined(token) => hand = Some(token),
    }
  }
  if let Some(token) = in_hand_or_read(hand.take())? {
    match register_value_from(token, RegisterType::Glue, false)? {
      Scanned::Value(Some(n)) => return Ok(Number::new(s * Glue::from(n).value_of())),
      Scanned::Value(None) => {},
      Scanned::Declined(token) => hand = Some(token),
    }
  }
  {
    let next = match hand {
      Some(token) => Some(token),
      None => read_token()?,
    };
    // Perl Gullet.pm:904-905: the primary message is just "Missing number,
    // treated as zero"; the processing context and the unexpected-token
    // (showUnexpected) are SEPARATE Error details rendered on their own
    // lines. Render the tokens with ToString/Stringify, not Rust-Debug
    // (which leaks `Some("\\relax")` into user-facing diagnostics).
    let current = get_current_token()
      .map(|t| t.to_string())
      .unwrap_or_default();
    let unexpected = match next {
      Some(t) => s!("Next token is {}", t.stringify()),
      None => s!("Input is empty"),
    };
    Warn!(
      "expected",
      "<number>",
      "Missing number, treated as zero",
      s!("while processing {current}"),
      unexpected
    );
    if let Some(next) = next {
      unread_one(next);
    }
    Ok(Number::new(0))
  }
}

/// ```bnf
/// <normal integer> = <internal integer> | <integer constant>
///   | '<octal constant><one optional space> | "<hexadecimal constant><one optional space>
///   | `<character token><one optional space>
/// ```
pub fn read_normal_integer() -> Result<Option<Number>> {
  match read_x_token(None, false, None)? {
    None => Ok(None),
    Some(token) => match normal_integer_from(token)? {
      Scanned::Value(value) => Ok(value),
      Scanned::Declined(token) => {
        unread_one(token); // Unread
        Ok(None)
      },
    },
  }
}

/// tex.web §445: an integer constant (decimal, octal or hexadecimal) of 2^31 or
/// more is "Number too big", and its value is `infinity` = 2^31 − 1. An Error,
/// as TeX's: the recovered value is not the author's (OXIDIZED_DESIGN #519).
fn number_too_big(n: i64) -> Result<i64> {
  if n > MAX_INTEGER {
    Error!(
      "expected",
      "<number>",
      "Number too big.",
      s!("{n} clamped to {MAX_INTEGER} (tex.web §445)")
    );
    Ok(MAX_INTEGER)
  } else {
    Ok(n)
  }
}

/// tex.web §460 `attach_sign`: a scanned dimension whose magnitude reaches
/// 2^30 sp (`arith_error`, or `abs(cur_val) >= @'10000000000`) is "Dimension
/// too large", and its value is `max_dimen` (16383.99998pt), negated only for
/// the scan's own `<optional signs>` (`negative`) — a negative internal unit
/// (`2000000000\dimen0` with `\dimen0` < 0) gives +max_dimen, as pdfTeX
/// prints it. `scaled` is the fixed-point product, `Err(_)` when it left the
/// i64 range. An Error, as for `number_too_big`, a Warning in a box measured by our approximation
/// ([`approximated_measure`]).
pub fn dimension_too_large(scaled: std::result::Result<i64, i64>, negative: bool) -> Result<i64> {
  match scaled {
    Ok(v) if v.abs() <= MAX_DIMEN => Ok(v),
    _ => {
      let detail = "clamped to max_dimen (tex.web §460)";
      match approximated_measure() {
        Some((ours, true)) => Warn!("expected", "<dimen>", "Dimension too large.", detail, ours),
        Some((ours, false)) => Info!("expected", "<dimen>", "Dimension too large.", detail, ours),
        None => Error!("expected", "<dimen>", "Dimension too large.", detail),
      }
      Ok(if negative { -MAX_DIMEN } else { MAX_DIMEN })
    },
  }
}

/// <normal integer> from the token in hand (TeX's `cur_tok`, read with expansion), or the token
/// back when it starts none.
fn normal_integer_from(token: Token) -> Result<Scanned<Number>> {
  let cc = token.get_catcode();
  // tex.web §440-448 `scan_int` inspects the token's command/char codes
  // and never stringifies it; the decimal arm is the only one that needs
  // the text, so the common internal-quantity case (`\pgf@x`, a count
  // register) pays no String — this ran once per number read.
  let is_decimal_start = cc == Catcode::OTHER
    && token.with_str(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
  if is_decimal_start {
    // Read decimal literal, accumulating the digits as tex.web §444-445
    // does (no string). The accumulation saturates at i64::MAX; the
    // constant is then held to TeX's `infinity` (`number_too_big`).
    let mut n = token.with_str(|s| s.parse::<i64>().unwrap_or(i64::MAX));
    let end = loop {
      let Some(next) = read_x_token(None, false, None)? else {
        break None;
      };
      let digit = next.with_str(|s| {
        let mut chars = s.chars();
        match (chars.next(), chars.next()) {
          (Some(c), None) => c.to_digit(10),
          _ => None,
        }
      });
      match digit {
        Some(d) => {
          n = n
            .checked_mul(10)
            .and_then(|v| v.checked_add(i64::from(d)))
            .unwrap_or(i64::MAX)
        },
        None => break Some(next),
      }
    };
    // <one optional space> (`read_digits`' skip).
    if let Some(end) = end
      && !is_space_or_implicit_space(&end)
    {
      unread_scanned(end);
    }
    Ok(Scanned::Value(Some(Number::new(number_too_big(n)?))))
  } else if token == T_OTHER!("'") {
    // Read Octal literal. Perl: `Number(oct(readDigits(...)))`, and
    // Perl's `oct("")` is 0 — so a `'` with no octal digit following
    // yields 0 (TeX's "Missing number, treated as zero"), NOT a fatal
    // error. Mirror that, and clamp overflow to i64::MAX like the
    // decimal arm rather than propagating a ParseIntError.
    let digits = read_digits(is_octal_digit, true)?;
    let decimal = if digits.is_empty() {
      0
    } else {
      i64::from_str_radix(&digits, 8).unwrap_or(i64::MAX)
    };
    Ok(Scanned::Value(Some(Number::new(number_too_big(decimal)?))))
  } else if token == T_OTHER!("\"") {
    //  Read Hex literal. Perl: `Number(hex(readDigits(...)))`, and
    // Perl's `hex("")` is 0 — so a `"` with no hex digit following
    // yields 0, NOT a fatal error. (Witness 2008.10843: mdwmath.sty
    // raw-load reads a bare `"` with no hex digit → previously a
    // `Fatal:Document:Generic(ParseIntError)` aborting the run.)
    let digits = read_digits(is_hex_digit, true)?;
    let decimal = if digits.is_empty() {
      0
    } else {
      i64::from_str_radix(&digits, 16).unwrap_or(i64::MAX)
    };
    Ok(Scanned::Value(Some(Number::new(number_too_big(decimal)?))))
  } else if token == T_OTHER!("`") {
    //  Read Charcode: `<character token><one optional space>
    // The leading `\` is stripped only from a control-sequence token
    // (`\a` → 'a', `\\` → '\'). Perl (Gullet.pm L926 `s/^\\//`) strips
    // it from a catcode-12 backslash *character* too, so `` `\ `` after
    // `\detokenize`/`\string` reads as 0 instead of TeX's 92 — see
    // KNOWN_PERL_ERRORS "backquote charcode of a detokenized backslash"
    // (witness bibleref-parse.sty L481-486 `\brp@ifcs`).
    let (mut s, is_cs) = match read_token()? {
      None => (String::new(), false),
      Some(next) => {
        // tex.web §442: a brace read as a character constant is NOT a
        // group for ALIGN_STATE — `get_token` counted it, so undo that.
        // This is what makes the `\iffalse{\fi\ifnum0=`}\fi` idiom
        // (expl3 `\group_align_safe_begin:`, amsmath) leave align_state
        // +1 with no group open, so an alignment-catcode token inside
        // a delimited-macro definition in a tabular cell (l3tl
        // `\tl_replace_all` with a rescanned `_`(4), l3doc `\marg` in
        // `syntax`) is not mistaken for the cell end. Perl Gullet.pm:926
        // omits the undo (SHARED).
        match next.get_catcode() {
          Catcode::BEGIN => decrement_align_group_count(),
          Catcode::END => increment_align_group_count(),
          _ => {},
        }
        // A space token's character code is 32 whatever its text
        // (tex.web §289; an end-of-line space carries "\n" — batch 56gc,
        // the same normalization as `Token::get_charcode`).
        if next.get_catcode() == Catcode::SPACE {
          (" ".to_string(), false)
        } else {
          (next.to_string(), next.get_catcode() == Catcode::CS)
        }
      },
    };
    if is_cs && s.starts_with('\\') {
      s.remove(0);
    }
    let s_char = s.chars().next().unwrap_or('\0');
    // Perl: skip1Space($self, 1); — expanded space-skip after charcode
    skip_one_space(true)?;
    Ok(Scanned::Value(Some(Number::new(s_char as i64)))) //  Only a character token!!! NOT expanded!!!!
  } else {
    Ok(
      match register_value_from(token, RegisterType::Number, false)? {
        Scanned::Value(value) => Scanned::Value(value.map(Number::from)),
        Scanned::Declined(token) => Scanned::Declined(token),
      },
    )
  }
}

///======================================================================
/// Float, a floating point number.
/// Similar to factor, but does NOT accept comma!
/// This is NOT part of TeX, but is convenient.
pub fn read_float() -> Result<Float> {
  let _scan = NumberScan::begin();
  let is_negative = read_optional_signs()?;
  let s = if is_negative { -1.0 } else { 1.0 };
  let mut string = read_digits(is_decimal_digit, true)?;
  let mut token = read_x_token(None, false, None)?;
  if token.is_some() && token.as_ref().unwrap().get_sym() == pin!(".") {
    string = s!("{string}.{}", read_digits(is_decimal_digit, true)?);
    token = read_x_token(None, false, None)?;
  }
  let n_opt: Option<f64> = if !string.is_empty() {
    if let Some(t) = token
      && t.get_catcode() != Catcode::SPACE
    {
      unread_one(t);
    }
    // Same rationale as read_normal_integer above: malformed float
    // literals (e.g. very long digit runs, "1e" without exponent)
    // should degrade to 0.0 rather than panic.
    Some(string.parse::<f64>().unwrap_or(0.0))
  } else {
    if let Some(t) = token {
      unread_one(t); // Unread
    }
    read_normal_integer()?.map(|v| v.value_of() as f64)
  };

  if let Some(n) = n_opt {
    Ok(Float::new_f64(s * n))
  } else {
    Ok(Float::new_f64(0.0))
  }
}

fn read_internal_integer() -> Result<Option<Number>> {
  match read_register_value(RegisterType::Number)? {
    None => Ok(None),
    Some(val) => Ok(Some(val.into())),
  }
}
fn read_internal_dimension() -> Result<Option<Dimension>> {
  match read_register_value(RegisterType::Dimension)? {
    None => Ok(None),
    Some(val) => Ok(Some(val.into())),
  }
}
fn read_internal_glue() -> Result<Option<Glue>> {
  match read_register_value(RegisterType::Glue)? {
    None => Ok(None),
    Some(val) => Ok(Some(val.into())),
  }
}

//======================================================================
// Dimensions
//======================================================================
// ```
// <dimen> = <optional signs><unsigned dimen>
// <unsigned dimen> = <normal dimen> | <coerced dimen>
// <coerced dimen> = <internal glue>
// ```
pub fn read_dimension() -> Result<Dimension> {
  let _scan = NumberScan::begin();
  // tex.web §448 scan_dimen: the token after the signs is tested in hand for an internal
  // dimension, then glue (as `read_number`), and put back once for the factor.
  let (is_negative, mut hand) = scan_optional_signs()?;
  if let Some(token) = in_hand_or_read(hand.take())? {
    match register_value_from(token, RegisterType::Dimension, false)? {
      Scanned::Value(Some(d)) => {
        let d = Dimension::from(d);
        return Ok(if is_negative { d.negate() } else { d });
      },
      Scanned::Value(None) => {},
      Scanned::Declined(token) => hand = Some(token),
    }
  }
  if let Some(token) = in_hand_or_read(hand.take())? {
    match register_value_from(token, RegisterType::Glue, false)? {
      Scanned::Value(Some(d)) => {
        let d = Glue::from(d);
        return Ok(Dimension::new(if is_negative {
          d.negate().value_of()
        } else {
          d.value_of()
        }));
      },
      Scanned::Value(None) => {},
      Scanned::Declined(token) => hand = Some(token),
    }
  }
  if let Some(token) = hand {
    unread_one(token);
  }
  if let Some(d) = read_factor()? {
    let (num, den) = match read_unit()? {
      Some(ratio) => ratio,
      None => {
        Warn!(
          "expected",
          "<unit>",
          "Illegal unit of measure (pt inserted)."
        );
        (1, 1)
      },
    };
    let d_signed = if is_negative { -d } else { d };
    // tex.web §460 attach_sign: "Dimension too large" at 2^30 sp, the value
    // clamped to max_dimen (the i128 product once wrapped to garbage past the
    // i64 range: `200000000000\dimen0`, chinesechess.sty:2016-2020).
    Ok(Dimension::new(dimension_too_large(
      fixpoint_unit_checked(d_signed, num, den),
      is_negative,
    )?))
  } else {
    // Perl Gullet.pm:972: the type is named in the primary message
    // ("(Dimension)") and "while processing X" is a separate detail
    // (ToString of the current token, not Rust-Debug).
    let cur = get_current_token()
      .map(|t| t.to_string())
      .unwrap_or_default();
    Warn!(
      "expected",
      "<number>",
      "Missing number (Dimension), treated as zero.",
      s!("while processing {cur}")
    );
    Ok(Dimension::new(0))
  }
}

// ```
// <unit of measure> = <optional spaces><internal unit>
//     | <optional true><physical unit><one optional space>
// <internal unit> = em <one optional space> | ex <one optional space>
//     | <internal integer> | <internal dimen> | <internal glue>
// <physical unit> = pt | pc | in | bp | cm | mm | dd | cc | sp
// ```

/// Read a unit, returning the exact TeX `(num, den)` conversion fraction (see
/// [`convert_unit_ratio`] / `numeric_ops::fixpoint_unit`). Internal/coerced units
/// (`\wd0`, `\dimen`, glue) yield `(value_sp, 65536)` — the `floor(fix·v/65536)`
/// path of tex.web §8983, exact in integer arithmetic.
pub fn read_unit() -> Result<Option<(i64, i64)>> {
  let unit_opt = if let Some(u) = read_keyword(&["ex", "em", "zw", "zh"])? {
    skip_one_space(true)?;
    Some(convert_unit_ratio(u))
  } else if let Some(u) = read_internal_integer()? {
    Some((u.value_of(), UNITY)) // These are coerced to number=>sp
  } else if let Some(u) = read_internal_dimension()? {
    Some((u.value_of(), UNITY))
  } else if let Some(u) = read_internal_glue()? {
    Some((u.value_of(), UNITY))
  } else {
    read_keyword(&["true"])?; // But ignore, we're not bothering with mag...
    if let Some(u) = read_keyword(&["pt", "pc", "in", "bp", "cm", "mm", "dd", "cc", "sp", "px"])? {
      skip_one_space(true)?;
      Some(convert_unit_ratio(u))
    } else {
      None
    }
  };
  Ok(unit_opt)
}

//======================================================================
// Glue
//======================================================================
// <glue> = <optional signs><internal glue> | <dimen><stretch><shrink>
// <stretch> = plus <dimen> | plus <fil dimen> | <optional spaces>
// <shrink>  = minus <dimen> | minus <fil dimen> | <optional spaces>
pub fn read_glue() -> Result<Glue> {
  let _scan = NumberScan::begin();
  let is_negative = read_optional_signs()?;
  if let Some(n) = read_internal_glue()? {
    if is_negative { Ok(n.negate()) } else { Ok(n) }
  } else {
    let mut d = read_dimension()?;
    if is_negative {
      d = d.negate();
    }
    let (r1, f1) = match read_keyword(&["plus"])? {
      Some(_) => read_rubber(false)?,
      None => (None, None),
    };
    let (r2, f2) = match read_keyword(&["minus"])? {
      Some(_) => read_rubber(false)?,
      None => (None, None),
    };

    Ok(Glue::new_spec(
      &d.value_of().to_string(),
      r1.map(|v| v as f64),
      f1,
      r2.map(|v| v as f64),
      f2,
    ))
  }
}

pub fn read_rubber(mu: bool) -> Result<(Option<i64>, Option<FillCode>)> {
  let is_negative = read_optional_signs()?;
  let s = if is_negative { -1 } else { 1 };
  match read_factor()? {
    None => {
      let f = if mu {
        read_mu_dimension()?.value_of()
      } else {
        read_dimension()?.value_of()
      };
      Ok((Some(f * s), None))
    },
    Some(f) => match read_keyword(&["filll", "fill", "fil"])? {
      Some(fil) => Ok((Some(fixpoint(s as f64 * f, None)), FillCode::from(fil))),
      None => {
        let ratio = if mu {
          match read_mu_unit()? {
            None => {
              Warn!(
                "expected",
                "<unit>",
                "Illegal unit of measure (mu inserted)."
              );
              None
            },
            some => some,
          }
        } else {
          match read_unit()? {
            None => {
              Warn!(
                "expected",
                "<unit>",
                "Illegal unit of measure (pt inserted)."
              );
              None
            },
            some => some,
          }
        };
        let val = s as f64 * f;
        // The <dimen> of a glue component is `scan_dimen`'s (§460).
        let sp = match ratio {
          Some((num, den)) => dimension_too_large(fixpoint_unit_checked(val, num, den), s < 0)?,
          None => fixpoint(val, None),
        };
        Ok((Some(sp), None))
      },
    },
  }
}

//======================================================================
// Mu Glue
//======================================================================
// <muglue> = <optional signs><internal muglue> | <mudimen><mustretch><mushrink>
// <mustretch> = plus <mudimen> | plus <fil dimen> | <optional spaces>
// <mushrink> = minus <mudimen> | minus <fil dimen> | <optional spaces>
pub fn read_mu_glue() -> Result<MuGlue> {
  let _scan = NumberScan::begin();
  let is_negative = read_optional_signs()?;
  if let Some(n) = read_internal_mu_glue()? {
    Ok(if is_negative { n.negate() } else { n })
  } else {
    let mut d = read_mu_dimension()?;
    if is_negative {
      d = d.negate()
    }
    let (r1, f1) = if read_keyword(&["plus"])?.is_some() {
      read_rubber(true)?
    } else {
      (None, None)
    };
    let (r2, f2) = if read_keyword(&["minus"])?.is_some() {
      read_rubber(true)?
    } else {
      (None, None)
    };
    Ok(MuGlue::new_full(d.value_of(), r1, f1, r2, f2))
  }
}

//======================================================================
// Mu Dimensions
//======================================================================
// <mudimen> = <optional signs><unsigned mudimem>
// <unsigned mudimen> = <normal mudimen> | <coerced mudimen>
// <normal mudimen> = <factor><mu unit>
// <mu unit> = <optional spaces><internal muglue> | mu <one optional space>
// <coerced mudimen> = <internal muglue>
pub fn read_mu_dimension() -> Result<MuDimension> {
  let _scan = NumberScan::begin();
  let is_negative = read_optional_signs()?;
  if let Some(mut m) = read_factor()? {
    let munit = read_mu_unit()?;
    if munit.is_none() {
      Warn!(
        "expected",
        "<unit>",
        "Illegal unit of measure (mu inserted)."
      );
    }
    if is_negative {
      m *= -1.0;
    }
    // `scan_dimen` with `mu` (§456) ends in the same `attach_sign` (§460).
    let sp = match munit {
      Some((num, den)) => dimension_too_large(fixpoint_unit_checked(m, num, den), is_negative)?,
      None => fixpoint(m, None),
    };
    Ok(MuDimension::new(sp))
  } else if let Some(mglue) = read_internal_mu_glue()? {
    let m = if is_negative { mglue.negate() } else { mglue };
    Ok(MuDimension::new(m.value_of()))
  } else {
    Warn!("expected", "<mudimen>", "Expecting mudimen; assuming 0");
    Ok(MuDimension::new(0))
  }
}

pub fn read_mu_unit() -> Result<Option<(i64, i64)>> {
  if read_keyword(&["mu"])?.is_some() {
    skip_one_space(true)?;
    Ok(Some((UNITY, UNITY))) // effectively, scaled mu
  } else if let Some(m) = read_internal_mu_glue()? {
    Ok(Some((m.value_of(), UNITY)))
  } else {
    Ok(None)
  }
}

fn read_internal_mu_glue() -> Result<Option<MuGlue>> {
  match read_register_value(RegisterType::MuGlue)? {
    None => Ok(None),
    Some(val) => Ok(Some(val.into())),
  }
}

/// The right-hand side of a token-list assignment, `\toks<n>=…`, `\everypar=…`
/// (tex.web §1226-1227), after its optional `=`: the next non-blank
/// non-`\relax` token, expanding (§404, `get_x_token`, which at a file's end
/// goes on in the enclosing input). A left brace, explicit or implicit
/// (`\toks0=\bgroup abc}`), opens the balanced text, read at `absorbing`
/// status (`scan_toks(false, false)`, [`read_balanced_text`]); a token-list
/// register or parameter gives its value. Any other token is the value
/// itself, as in Perl (Gullet.pm:824-842 `readTokensValue`), after TeX's
/// error, "Missing { inserted" (§403 `scan_left_brace`; TeX then absorbs up to
/// the next `}`).
/// Perl reads the token unexpanded and recurses on an expandable one, so a
/// `\relax`, an implicit brace or a file end before the text lost it:
/// Paul Taylor's diagrams.sty:15 `\toks0=\bgroup}` stored `\bgroup`, and its
/// `}` closed a group (arXiv 2605.02221, 2605.25087).
/// Guards: `token_kernel_gaps::*`.
pub fn read_tokens_value() -> Result<Tokens> {
  let Some(token) = read_non_blank_non_relax()? else {
    return Ok(Tokens!());
  };
  if is_left_brace(&token) {
    return read_balanced_text(ExpansionLevel::Off, false);
  }
  match lookup_register_definition(&token) {
    Some(defn)
      if matches!(
        defn.register_type(),
        Some(RegisterType::Tokens) | Some(RegisterType::Token)
      ) =>
    {
      let args = defn.read_arguments()?;
      Ok(defn.value_of(args).map(Into::into).unwrap_or_default())
    },
    _ => {
      Error!("expected", "{", "Missing { inserted");
      Ok(Tokens!(token))
    },
  }
}

/// tex.web §404 "Get the next non-blank non-relax non-call token": expanded (a `\protected` macro too, as
/// `get_x_token` expands it), past spaces and implicit spaces, `\relax` and `\noexpand`ed tokens (`relax`, §358);
/// an undefined control sequence is reported by `expand` and discarded (§370), as the csname reader does — the scan
/// goes on, so `\hbox\undefined{…}` is still the box of `{…}`.
pub fn read_non_blank_non_relax() -> Result<Option<Token>> {
  loop {
    match read_x_token(Some(false), false, Some(true))? {
      Some(t)
        if is_space_or_implicit_space(&t)
          || t.defined_as(&TOKEN_RELAX)
          || t.is_noexpand_family()
          || (t.get_catcode() == Catcode::CS && is_error_stub(&t)) => {},
      other => return Ok(other),
    }
  }
}

/// tex.web §406 "Get the next non-blank non-call token": `get_x_token`, so a `\protected` macro expands too, past
/// spaces and implicit spaces (`cur_cmd=spacer`); an undefined control sequence is reported by `expand` and
/// discarded (§370), as in [`read_non_blank_non_relax`]. §577 `scan_font_ident` reads a font identifier with it.
pub fn read_non_blank_non_call() -> Result<Option<Token>> {
  loop {
    match read_x_token(Some(false), false, Some(true))? {
      Some(t) if is_space_or_implicit_space(&t) || (t.is_active_or_cs() && is_error_stub(&t)) => {},
      other => return Ok(other),
    }
  }
}

/// tex.web §403 `scan_left_brace`: the next non-blank non-relax token ([`read_non_blank_non_relax`]) is a `{`
/// ([`is_left_brace`]); any other is put back with "Missing { inserted", and the group is taken as begun.
pub fn scan_left_brace() -> Result<()> {
  match read_non_blank_non_relax()? {
    Some(t) if is_left_brace(&t) => {},
    other => {
      Error!("expected", "{", "Missing { inserted");
      if let Some(t) = other {
        unread_one(t);
      }
    },
  }
  Ok(())
}

/// tex.web's `cur_cmd=left_brace`: a character of catcode 1, or a control
/// sequence or active character `\let` to one (`\bgroup`).
pub fn is_left_brace(token: &Token) -> bool {
  token.get_catcode() == Catcode::BEGIN
    || (token.get_catcode().is_active_or_cs()
      && with_meaning(
        token,
        |m| matches!(m, Some(Stored::Token(t)) if t.get_catcode() == Catcode::BEGIN),
      ))
}

/// tex.web's `cur_cmd=right_brace` (§1068 `handle_right_brace`): a character of catcode 2, or a control
/// sequence or active character `\let` to one (`\egroup`). The closer that matches [`is_left_brace`]'s opener:
/// under `\catcode`\<=1 \catcode`\>=2`, `\hbox<…>` is a box (2606.11726's plain-TeX macros), where Perl's
/// `defined_as(T_END)` knew only `}`.
pub fn is_right_brace(token: &Token) -> bool {
  token.get_catcode() == Catcode::END
    || (token.get_catcode().is_active_or_cs()
      && with_meaning(
        token,
        |m| matches!(m, Some(Stored::Token(t)) if t.get_catcode() == Catcode::END),
      ))
}

/// Discard any run of spaces at the head of the input — Perl
/// `Package.pm:SkipSpaces`.
///
/// Reads past the spaces via [`read_non_space`] and pushes the first
/// non-space token back, so the caller's next read starts on real content.
/// End of input is not an error: there is simply nothing to unread.
pub fn skip_spaces() -> Result<()> {
  if let Some(t) = read_non_space()? {
    unread_one(t);
  }
  Ok(())
}

/// Check if a token is a space token (catcode SPACE) or an "implicit space"
/// (a CS or ACTIVE token `\let` to a space token).
/// See TeXbook p269: `<one optional space>` absorbs both explicit and implicit spaces.
/// (tex.web's `cur_cmd=spacer`.)
pub fn is_space_or_implicit_space(token: &Token) -> bool {
  if token.get_catcode() == Catcode::SPACE {
    return true;
  }
  // Check for implicit space: CS/ACTIVE let to a space token
  if token.get_catcode() == Catcode::CS || token.get_catcode() == Catcode::ACTIVE {
    return with_meaning(
      token,
      |m| matches!(m, Some(Stored::Token(t)) if t.get_catcode() == Catcode::SPACE),
    );
  }
  false
}

/// Put back a token an EXPANDING scan read but does not use (TeX's
/// `back_input` of `cur_tok`). A `\noexpand`'d token goes back as its plain
/// self: `\noexpand` suppresses expansion only for the read that met it
/// (tex.web:7509-7514); get_x_token leaves the plain control sequence in
/// `cur_tok` (:7837-7838), and the optional-space check just calls `back_input`
/// (:8755-8757). The marker survived instead, and a later `\csname` met
/// `\special_relax\foo`: trimspaces' `\trim@spaces` on an argument starting with
/// a macro (`\romannumeral-`\q\noexpand\foo`), yquant-doc's 501-error runaway.
/// Perl alike (KNOWN_PERL_ERRORS #255). Guard:
/// `perfect_kernel_batch56::noexpand_marker_does_not_survive_a_scan`.
fn unread_scanned(token: Token) { unread_one(token.noexpand_shadowed().unwrap_or(token)); }

/// Skip one optional space.
/// If `expanded` is true, acts like `<one optional space>` and expands tokens (readXToken).
/// Perl: skip1Space($self, $expanded)
pub fn skip_one_space(expanded: bool) -> Result<()> {
  let token = if expanded {
    read_x_token(None, false, None)?
  } else {
    read_token()?
  };
  if let Some(t) = token
    && !is_space_or_implicit_space(&t)
  {
    if expanded {
      unread_scanned(t);
    } else {
      unread_one(t);
    }
  }
  Ok(())
}

//======================================================================
// some helpers...

// <optional signs> = <optional spaces> | <optional signs><plus or minus><optional spaces>
// returns false if None, or positive, true if negative
pub fn read_optional_signs() -> Result<bool> {
  let (sign, next) = scan_optional_signs()?;
  if let Some(t) = next {
    unread_one(t); // Unread and end
  }
  Ok(sign)
}

/// <optional signs>, returning whether they are negative and the token after them (TeX's
/// `cur_tok`, read with expansion and not put back).
fn scan_optional_signs() -> Result<(bool, Option<Token>)> {
  let _operand = OperandRead::begin();
  let mut sign = false;
  while let Some(t) = read_x_token(None, false, None)? {
    let sym = t.get_sym();
    if sym == pin!("-") {
      sign = !sign;
    } else if (sym != pin!("+")) && !is_space_or_implicit_space(&t) {
      return Ok((sign, Some(t)));
    }
  }
  Ok((sign, None))
}

/// The token in hand, or the next one read with expansion.
fn in_hand_or_read(hand: Option<Token>) -> Result<Option<Token>> {
  match hand {
    Some(token) => Ok(Some(token)),
    None => read_x_token(None, false, None),
  }
}

/// Scan digits with expansion, returning them with the token that ended them
/// (TeX's `cur_tok`), which is NOT put back.
fn scan_digits(is_digit: fn(char) -> bool) -> Result<(String, Option<Token>)> {
  let mut result = String::new();
  while let Some(token) = read_x_token(None, false, None)? {
    let digit_opt = token.with_str(|s| {
      let mut chars = s.chars();
      match (chars.next(), chars.next()) {
        (Some(c), None) if is_digit(c) => Some(c),
        _ => None,
      }
    });
    match digit_opt {
      Some(digit) => result.push(digit),
      None => return Ok((result, Some(token))),
    }
  }
  Ok((result, None))
}

fn read_digits(is_digit: fn(char) -> bool, skip: bool) -> Result<String> {
  let (digits, end) = scan_digits(is_digit)?;
  if let Some(token) = end
    && !(skip && is_space_or_implicit_space(&token))
  {
    unread_scanned(token);
  }
  Ok(digits)
}

// ```
// <factor> = <normal integer> | <decimal constant>
// <decimal constant> = . | , | <digit><decimal constant> | <decimal constant><digit>
// ```
/// Return a number (Rust f64 number)
pub fn read_factor() -> Result<Option<f64>> {
  // scan_dimen tests the token that ended the digits (`cur_tok`) for the
  // decimal point without reading it again (tex.web §448, §452), then puts it
  // back once, a `\noexpand`'d token as its plain self (`unread_scanned`).
  let (mut factor, mut token_opt) = scan_digits(is_decimal_digit)?;
  if let Some(ref token) = token_opt {
    let sym = token.get_sym();
    if sym == pin!(".") || sym == pin!(",") {
      let (fraction, end) = scan_digits(is_decimal_digit)?;
      factor = s!("{factor}.{fraction}");
      token_opt = end;
    }
  }

  // Note: zero is an edge case with the unwrap_or fallback, handle it
  if !factor.is_empty() {
    // The integer part is `scan_int`'s (§448), held to `infinity` (§445).
    let (whole, fraction) = factor.split_once('.').unwrap_or((factor.as_str(), ""));
    let value = whole
      .parse::<i64>()
      .unwrap_or(if whole.is_empty() { 0 } else { i64::MAX });
    if number_too_big(value)? != value {
      factor = s!("{MAX_INTEGER}.{fraction}");
    }
    let factor_f64: f64 = factor.parse::<f64>().unwrap_or(0.0);
    if let Some(token) = token_opt
      && token.get_catcode() != Catcode::SPACE
    {
      unread_scanned(token);
    }
    Ok(Some(factor_f64))
  } else {
    // No digits: back_input, and scan_int reads the token again (§448).
    if let Some(token) = token_opt {
      unread_scanned(token);
    }
    match read_normal_integer()? {
      None => Ok(None),
      Some(n) => Ok(Some(n.value_of() as f64)),
    }
  }
}

/// Fully expand `tokens` and return the result, without digesting them.
///
/// Port of Perl `Package.pm:Expand` L950-955. The tokens are read from a fresh
/// mouth wrapped in `{`…`}` and consumed with `readBalanced` — the braces are
/// what bound the expansion to exactly this material, so an unbalanced or
/// runaway body cannot walk off into whatever follows in the real input.
///
/// See [`do_expand_partially`] for the expand-until-unexpandable variant.
pub fn do_expand<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  let tokens: Tokens = tokens.into();
  reading_from_mouth(Mouth::default(), move || -> Result<Tokens> {
    {
      unread_one(T_END!());
      unread(tokens);
      unread_one(T_BEGIN!());
    }
    read_balanced(ExpansionLevel::Full, false, true)
  })
}

/// As [`do_expand`], but stopping at the first unexpandable token of each
/// branch ([`ExpansionLevel::Partial`]) instead of expanding to the bitter end.
///
/// What a binding wants when it needs to *look* at what a macro produces —
/// resolving a `\newcommand` alias, say — without forcing the primitives
/// underneath it, whose expansion has side effects the caller is not ready for.
pub fn do_expand_partially<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  let tokens: Tokens = tokens.into();
  reading_from_mouth(Mouth::default(), move || -> Result<Tokens> {
    {
      unread_one(T_END!());
      unread(tokens);
      unread_one(T_BEGIN!());
    }
    read_balanced(ExpansionLevel::Partial, false, true)
  })
}

/// Is `token` an alignment column end — a tab or a row end — and which one: the `COLUMN_ENDS` entry (the token
/// to act on, its keyword, whether it is hidden), or `(token, "align", false)` for a tab.
///
/// tex.web §342/§789 insert the v-template when `get_next` yields `cur_cmd` ∈ {`tab_mark`, `car_ret`}: a column
/// end is recognized by its COMMAND CODE, which `\let` copies and `\def` replaces. So `\let\myspan\span` ends a
/// cell, while after `\def\span{\mathrm{span}}` a `\span` is a macro call — expanded, never a column end. A
/// LaTeXML primitive's command code is its defining cs: `\let` copies the `Primitive`/`Constructor` with that cs
/// (and the format dump restores such copies as aliases of the cs), while `\def`/`\newcommand` make an
/// `Expandable`. So a binding that re-`DefPrimitive`s/`DefConstructor`s `\cr`, `\crcr` or `\span` under that name
/// makes a column end too; the frozen copies `\lx@span`/`\lx@frozen@cr` (tex_tables.rs) are column ends for the
/// same reason. Perl `Gullet.pm` L266-277 compares the token's meaning with the CURRENT meaning of each
/// end instead, so a redefined `\span` (or `\cr`) still matched itself and ended the cell (math0004102:
/// `\def\span{{\mathrm{span}}}` in an `eqnarray` cell split the cell at the `\span` and ran `^` out of math).
/// Guard: `perfect_kernel_batch65::redefined_span_is_a_macro_not_a_column_end`.
pub fn is_column_end(token: &Token) -> Option<(Token, &'static str, bool)> {
  match token.get_catcode() {
    Catcode::ALIGN => Some((*token, "align", false)),
    Catcode::CS | Catcode::ACTIVE => with_meaning(token, |defn| {
      let primitive_cs = match defn? {
        // Perl Gullet.pm L273: if meaning is a Token with CC_ALIGN, treat as alignment tab
        Stored::Token(t) if t.get_catcode() == Catcode::ALIGN => {
          return Some((*token, "align", false));
        },
        Stored::Primitive(p) => p.cs,
        Stored::Constructor(c) => c.cs,
        _ => return None,
      };
      COLUMN_ENDS
        .iter()
        .find(|end| end.0 == primitive_cs)
        .copied()
    }),
    _ => None,
  }
}
/// Handle a marker token, by updating the current alignment group count
fn handle_marker(marker_token: Token) {
  if let Some(count) = marker_effect(&marker_token) {
    set_align_group_count(count);
  }
}

/// The alignment group count a marker token sets ([`handle_marker`], the dry skip's [`DryInput`]): the
/// `before-column` marker ends the u-part, and the column proper starts at 0. (`after-column` sets nothing.)
fn marker_effect(marker_token: &Token) -> Option<i32> {
  marker_token.with_str(|arg| (arg == "before-column").then_some(0))
}

/// The mouths open: the one in reading ([`Gullet::runtime`]) and those under it. [`open_mouth`] pushes nothing on the stack
/// when none is in reading, so the stack alone doesn't count them. A [`pushback_len`] compares only at one depth: a
/// constructor digests its argument in a mouth of its own (a rehearsal's notes, `token::FieldNotesHook`).
pub fn mouth_depth() -> usize {
  let g = gullet!();
  g.mouthstack.len() + usize::from(g.runtime.is_some())
}

thread_local! {
  /// The conversion's "Mouth is unexpectedly already closed" errors ([`reading_from_mouth`]'s budget).
  static MOUTH_CLOSED_ERRORS: Cell<usize> = const { Cell::new(0) };
}

/// Forgets the mouth-closed errors counted: a predecessor that spent the budget (0906.1883) silenced the next paper's
/// first ten and made its first a Fatal.
pub fn reset_mouth_closed_errors() { MOUTH_CLOSED_ERRORS.with(|c| c.set(0)); }

/// Do something, while reading tokens from a specific Mouth.
///
/// This reads ONLY from that mouth (or any mouth openned by code in that source),
/// and the mouth should end up empty afterwards, and only be closed here.
pub fn reading_from_mouth<R, FnR>(mouth: Mouth, reader: FnR) -> Result<R>
where FnR: FnOnce() -> Result<R> {
  let context_mouth_source = arena::pin(mouth.get_source());
  let outer_mouths = mouth_depth();
  // A cycle is only a cycle WITHIN one expansion context. Rather than
  // resetting the guard history here (an earlier fix that also BLINDED the
  // guard to outer loops whose body calls `do_expand` each iteration), give
  // this reading context a fresh SERIAL that `read_internal_token_checked`
  // mixes into every fingerprint: windows can never match across contexts, so
  // consecutive identical short expansions — the math0402448 xymatrix
  // per-cell `get_xmarg_id` stream that false-positived as a "loop" — stay
  // inert, while the OUTER context's serial (restored on exit) keeps outer
  // periodicity intact and detectable. PR #249 review P2-7.
  {
    let mut g = gullet_mut!();
    let outer = g.ctx_serial;
    g.ctx_stack.push(outer);
    g.ctx_next += 1;
    g.ctx_serial = g.ctx_next;
  }
  open_mouth(mouth, false); // only allow mouth to be explicitly closed here.
  let reader_result = reader();
  // Reading in this context is over (whether Ok or Err): restore the outer
  // context's serial before any cleanup/return path below.
  {
    let mut g = gullet_mut!();
    let restored = g.ctx_stack.pop().unwrap_or(0);
    g.ctx_serial = restored;
  }
  // If the reader returned an error (e.g., Fatal from token limit),
  // we STILL need to clean up the mouth to preserve the caller's state.
  let results: R = match reader_result {
    Ok(v) => v,
    Err(e) => {
      // Force-close our mouth and any mouth above it, by depth: another of the same name above ours (an "Anonymous
      // String", a `\scantokens`'s in a discarded run) is not ours, and stopping at it left ours open and took the
      // document's text next (`perfect_kernel_batchr1::a_run_over_budget_leaves_no_trace`).
      while mouth_depth() > outer_mouths {
        close_mouth(true).ok();
      }
      // Reset progress counter so subsequent processing isn't immediately killed
      gullet_mut!().restart_progress();
      return Err(e);
    },
  };
  // `mouth` must still be open, with (at worst) empty autoclosable mouths in front of it.
  // Rate-limit the "mouth closed" error — when the gullet gets into a state
  // where the cleanup loop keeps finding stale mouths above the target, the
  // same error can fire on EVERY caller of reading_from_mouth. Arxiv 0906.1883
  // (birkmult + local .cls) can trigger 10K+ such firings, one per stack frame.
  // Fatal out after 50 repeat firings so the process surfaces a clear "we lost
  // the mouth stack" signal instead of filling the log with identical messages.
  fn record_mouth_closed_error() { MOUTH_CLOSED_ERRORS.with(|c| c.set(c.get().saturating_add(1))); }
  fn should_emit_mouth_closed() -> bool { MOUTH_CLOSED_ERRORS.with(|c| c.get() < 10) }
  fn mouth_closed_budget_exhausted() -> bool { MOUTH_CLOSED_ERRORS.with(|c| c.get() >= 50) }
  loop {
    let mouth_source = gullet!()
      .runtime
      .as_ref()
      .map(|r| arena::pin(r.mouth.get_source()));
    if mouth_source == Some(context_mouth_source) {
      close_mouth(true)?;
      break;
    } else if gullet!().mouthstack.is_empty() {
      if should_emit_mouth_closed() {
        // `arena::to_string` clones the resolved &str into an owned String
        // BEFORE we hand it to Error! — a following `arena::pin` triggered
        // deep inside generate_message!/get_location() can grow the
        // interner's buffer and invalidate a borrowed &str (observed as
        // garbled, buffer-adjacent symbol content in 0906.1883 errors).
        let src = arena::to_string(context_mouth_source);
        Error!(
          "unexpected",
          "<closed>",
          "Mouth is unexpectedly already closed",
          s!("Reading from {src}, but it has already been closed.")
        );
      }
      record_mouth_closed_error();
      if mouth_closed_budget_exhausted() {
        Fatal!(
          Stomach,
          Recursion,
          "Too many unexpectedly-closed mouth errors (>50); gullet mouth-stack state is inconsistent"
        );
      }
      break;
    } else {
      let is_autoclosable = gullet!()
        .runtime
        .as_ref()
        .map(|r| r.autoclose)
        .unwrap_or(false);
      if is_autoclosable {
        // Auto-closable mouth (e.g. from \scantokens, raw_tex) — safe to close
        close_mouth(true)?;
      } else {
        // Non-autoclosable mouth that isn't our target — this means our target
        // mouth was already consumed. Don't close this mouth (it belongs to an
        // outer reading_from_mouth call). Just error and stop.
        if should_emit_mouth_closed() {
          let src = arena::to_string(context_mouth_source);
          Error!(
            "unexpected",
            "<closed>",
            "Mouth is unexpectedly already closed",
            s!(
              "Reading from {src}, but it has already been closed (found different non-closable mouth on top)."
            )
          );
        }
        record_mouth_closed_error();
        if mouth_closed_budget_exhausted() {
          Fatal!(
            Stomach,
            Recursion,
            "Too many unexpectedly-closed mouth errors (>50); gullet mouth-stack state is inconsistent"
          );
        }
        break;
      }
    }
  }
  Ok(results)
}

/// The reading context tokens are read in now, as `(serial, depth)`: the serial [`reading_from_mouth`] gives each
/// isolated context (a constructor's argument digested on its own; 0 for the document's own input, `\input` files
/// included), and how many such contexts are open. A `\left` records it (stomach.rs `record_left_group_input`), so that
/// only the end of the input it was read in closes its group (OXIDIZED_DESIGN #530).
pub fn reading_context() -> (u64, usize) {
  let g = gullet!();
  (g.ctx_serial, g.ctx_stack.len())
}

/// Whether the token just read ends an isolated reading context ([`reading_from_mouth`]: a token list digested on its
/// own, such as a constructor's argument `{$x}`, which may come wrapped in a further brace pair): only `}`s left in
/// its pushback and its mouth exhausted. A `}` read here is the argument's own closing brace, which TeX strips with the
/// argument — one end of a construct digested as a unit (stomach.rs `formula_ends_with_its_unit`, OXIDIZED_DESIGN
/// #553). `false` whenever a mouth of its own is still open in the context.
pub fn isolated_input_ends_here() -> bool {
  let mut g = gullet_mut!();
  if g.ctx_stack.is_empty() {
    return false;
  }
  match g.runtime.as_mut() {
    Some(runtime) => {
      !runtime.autoclose
        && runtime
          .pushback
          .iter()
          .all(|t| t.get_catcode() == Catcode::END)
        && !runtime.mouth.has_more_input()
    },
    None => false,
  }
}

/// The tokens the current input holds next, without reading them: the pushback, next-read first, then the current
/// mouth's next `max_lines` source lines (at most `max_chars` characters of them, [`Mouth::peek_text`]) tokenized by
/// a scratch mouth under the current catcodes as the iterator is drawn on, `max_tokens` in all. Nothing is read,
/// expanded or moved, so a catcode change the look-ahead runs past still applies to the text when it is really read.
/// Only the current mouth: the input levels outside it are not reached. The cost is bounded by the limits, not by the
/// length of the line or of the pending expansion. A look-ahead for a decision about what follows (stomach.rs
/// `formula_continues_past_par`, OXIDIZED_DESIGN #553).
pub fn peek_upcoming_tokens(
  max_lines: usize,
  max_chars: usize,
  max_tokens: usize,
) -> impl Iterator<Item = Token> {
  let (pending, text) = {
    let gullet = gullet!();
    match gullet.runtime.as_ref() {
      Some(runtime) => (
        runtime
          .pushback
          .iter()
          .rev()
          .take(max_tokens)
          .copied()
          .collect::<Vec<Token>>(),
        runtime.mouth.peek_text(max_lines, max_chars),
      ),
      None => (Vec::new(), String::new()),
    }
  };
  let mut scratch = if pending.len() < max_tokens && !text.is_empty() {
    Mouth::new(&text, None).ok()
  } else {
    None
  };
  pending
    .into_iter()
    .chain(std::iter::from_fn(move || scratch.as_mut()?.read_token()))
    .take(max_tokens)
}

/// Check if there is more input to be read from the current mouth
pub fn has_more_input() -> bool {
  match runtime!() {
    Some(ref mut runtime) => runtime.mouth.has_more_input(),
    None => false,
  }
}

thread_local! {
  /// How many speculative digestions are running ([`speculative_digestion`]).
  static SPECULATIVE_DIGESTIONS: Cell<usize> = const { Cell::new(0) };
}

/// A speculative digestion runs while this lives ([`speculative_digestion`]).
pub struct SpeculativeDigestion;

impl Drop for SpeculativeDigestion {
  fn drop(&mut self) { SPECULATIVE_DIGESTIONS.with(|runs| runs.set(runs.get() - 1)); }
}

/// A run of digestion whose output and assignments are all discarded starts (latexml_engine sect05.rs `speculative_run_read`,
/// the observer's rehearsal, `queue_digest::speculative_label_ink`), until the guard drops: the document does not end
/// in it. A `\end{document}`, `\enddocument`, `\@@end` or `\bye` it reads does nothing ([`flush`], the kernel's document
/// end), whatever text brought it there: a stored argument, `\closing{\end{document}}`, ended the real document with the
/// run otherwise, and took the whole body with it.
#[must_use]
pub fn speculative_digestion() -> SpeculativeDigestion {
  SPECULATIVE_DIGESTIONS.with(|runs| runs.set(runs.get() + 1));
  SpeculativeDigestion
}

/// Is a speculative digestion running ([`speculative_digestion`])?
pub fn in_speculative_digestion() -> bool { SPECULATIVE_DIGESTIONS.with(|runs| runs.get() != 0) }

/// Obscure, but the only way I can think of to End!! (see \bye or \end{document})
/// Flush all sources (close all pending mouth's)
///
/// In a speculative digestion ([`speculative_digestion`]) it does nothing: what a discarded run reads is not the end of
/// the document's input.
pub fn flush() {
  if in_speculative_digestion() {
    return;
  }
  let mut g = gullet_mut!();
  if let Some(ref mut runtime) = g.runtime {
    runtime.mouth.finish();
  }
  while !g.mouthstack.is_empty() {
    if let Some(mut entry) = g.mouthstack.pop_front() {
      entry.mouth.finish();
    }
  }
  g.runtime = Some(MouthRuntime {
    mouth:           Mouth::default(),
    pushback:        Vec::with_capacity(128),
    autoclose:       true,
    boundary:        BalancedBoundary::Transparent,
    insert_everyeof: false,
    eof_seen:        false,
    file_hooks:      None,
    watch:           PushbackWatch::default(),
  });
  g.mouthstack = VecDeque::new();
  note_current_mouth(&g);
}

/// Execute a function with a mutable reference to the current mouth
pub fn with_mouth_mut<FnR, R>(caller: FnR) -> R
where FnR: FnOnce(Option<&mut Mouth>) -> R {
  let mut gullet = gullet_mut!();
  let mouth_opt = match gullet.runtime {
    None => None,
    Some(ref mut runtime) => Some(&mut runtime.mouth),
  };
  caller(mouth_opt)
}

#[cfg(test)]
mod token_limit_tests {
  use super::*;

  /// A budget refuses the read past it and each one after, leaves the count as the reads made it, and leaves no due count
  /// on the fast path once it is off; a failed inner reading context keeps what is left of it.
  #[test]
  fn a_read_budget_ends_at_its_read_and_counts_what_was_read() {
    let tokens = || Tokens::new(vec![T_LETTER!("a"); 10]);
    reading_from_mouth(Mouth::default(), || {
      unread(tokens());
      let start = token_progress();
      let budget = read_budget(3);
      for _ in 0..3 {
        assert!(read_token()?.is_some());
      }
      for _ in 0..2 {
        let failed = read_token().unwrap_err();
        assert!(matches!(failed.category, ErrorCategory::ReadBudget));
      }
      assert_eq!(budget.end(), ReadBudgetEnd { reads: 3, over: true });
      assert_eq!(token_progress(), start + 3);
      assert!(read_token()?.is_some());
      assert_eq!(token_progress(), start + 4);

      // An inner context's failure resets the count, and takes nothing off what the budget has left.
      let start = token_progress();
      let budget = read_budget(4);
      assert!(read_token()?.is_some());
      let inner: Result<()> = reading_from_mouth(Mouth::default(), || {
        unread(tokens());
        assert!(read_token()?.is_some());
        fatal_free_failure()
      });
      assert!(inner.is_err());
      assert_eq!(token_progress(), 0);
      assert!(read_token()?.is_some());
      assert!(read_token()?.is_some());
      assert!(read_token().is_err());
      assert_eq!(budget.end(), ReadBudgetEnd { reads: 4, over: true });
      assert_eq!(token_progress(), start + 4);

      // A run the budget did not end leaves the count alone, whatever is left.
      let start = token_progress();
      let budget = read_budget(100);
      assert!(read_token()?.is_some());
      assert_eq!(budget.end(), ReadBudgetEnd { reads: 1, over: false });
      assert_eq!(token_progress(), start + 1);
      Ok(())
    })
    .unwrap();
  }

  /// A spent token limit given back ([`renew_spent_token_budget`], for a document kept after its Fatal) reads its whole
  /// budget again and still ends there: a loop the finishing phases re-enter fails at the same limit. A limit not
  /// spent is left as it is.
  #[test]
  fn a_renewed_token_limit_reads_its_budget_again_and_ends_there() {
    let saved = set_token_limit(Some(5));
    let reads = reading_from_mouth(Mouth::default(), || {
      unread(Tokens::new(vec![T_LETTER!("a"); 20]));
      let mut reads = Vec::new();
      for _ in 0..2 {
        let mut ok = 0;
        while read_token().is_ok() {
          ok += 1;
        }
        let fresh = renew_spent_token_budget();
        reads.push((ok, fresh, token_progress()));
      }
      assert!(read_token()?.is_some());
      reads.push((1, renew_spent_token_budget(), token_progress()));
      Ok(reads)
    })
    .unwrap();
    restore_token_limit(saved);
    assert_eq!(reads, vec![(5, true, 0), (5, true, 0), (1, false, 1)]);
  }

  /// An input mark reads "unread" until a token it held is read, though the tokens pushed in their place put an equal
  /// token at its last slot (a space, IEEEtran's `\IEEEauthorblockN{…}⏎\IEEEauthorblockA{…}`: 2401.11731, 1801.03314);
  /// a peek, a token read and put back, and tokens pushed on top leave it unread.
  #[test]
  fn an_input_mark_tells_a_refilled_slot_from_a_peek() {
    reading_from_mouth(Mouth::default(), || {
      unread(Tokens::new(vec![T_SPACE!(), T_CS!("\\next")]));
      let mark = input_mark();
      assert!(input_unread_since(&mark));
      // (a peek, and an expansion pushed on top)
      let peeked = read_token()?.unwrap();
      unread_one(peeked);
      assert!(input_unread_since(&mark));
      unread(Tokens::new(vec![T_LETTER!("a"), T_SPACE!()]));
      assert!(input_unread_since(&mark));
      assert_eq!(read_token()?, Some(T_LETTER!("a")));
      assert_eq!(read_token()?, Some(T_SPACE!()));
      assert!(input_unread_since(&mark));
      // (both tokens read, a longer list pushed whose token at the mark's last slot is a space again)
      assert_eq!(read_token()?, Some(T_SPACE!()));
      assert_eq!(read_token()?, Some(T_CS!("\\next")));
      unread(Tokens::new(vec![
        T_LETTER!("a"),
        T_SPACE!(),
        T_LETTER!("b"),
      ]));
      assert!(!input_unread_since(&mark));
      Ok(())
    })
    .unwrap();
  }

  /// Marks nest, each answering for its own length: a mark on top of another reads as read once what was pushed
  /// between them is read, the one below it still unread; a `\futurelet`'s two tokens read and put back leave the input
  /// unread, more than [`MARK_HELD`] read and put back read as read (the stricter answer), and a native reader's
  /// consumption (`consume_pushback_to`) as any read. A mark of a mouth since closed reads as read. A list read down
  /// while a mark is taken at each step (an author list a macro holds, `\authorlist` of 3,000 `\author`/`\affiliation`
  /// pairs: revRC1's memory probe) keeps one run on the watch, no copy of the pushback (`InputMark` holds no heap).
  #[test]
  fn input_marks_nest_and_keep_no_copy_of_the_pushback() {
    reading_from_mouth(Mouth::default(), || {
      let letters = |n: usize| Tokens::new((0..n).map(|_| T_LETTER!("x")).collect());
      unread(letters(8));
      let outer = input_mark();
      unread(letters(2));
      let inner = input_mark();
      unread(letters(1));
      assert_eq!(read_token()?, Some(T_LETTER!("x")));
      assert!(input_unread_since(&inner) && input_unread_since(&outer));
      read_token()?;
      assert!(!input_unread_since(&inner));
      assert!(input_unread_since(&outer));
      // (a `\futurelet` below the outer mark: two tokens read, put back)
      read_token()?;
      let (a, b) = (read_token()?.unwrap(), read_token()?.unwrap());
      unread(Tokens::new(vec![a, b]));
      assert!(input_unread_since(&outer));
      // (five read and put back)
      let five: Vec<Token> = (0..5).map(|_| read_token().unwrap().unwrap()).collect();
      unread(Tokens::new(five));
      assert!(!input_unread_since(&outer));
      let mark = input_mark();
      consume_pushback_to(pushback_len() - 1);
      assert!(!input_unread_since(&mark));
      // (a mark of a mouth since closed)
      let closed = reading_from_mouth(Mouth::default(), || {
        unread(letters(1));
        Ok(input_mark())
      })?;
      assert!(!input_unread_since(&closed));
      // (a list read down, a mark at each step)
      while read_token()?.is_some() {}
      unread(letters(12_000));
      let mut marks = Vec::new();
      for _ in 0..3_000 {
        marks.push(input_mark());
        for _ in 0..4 {
          read_token()?;
        }
      }
      assert!(marks.iter().all(|mark| !input_unread_since(mark)));
      assert!(
        gullet!()
          .runtime
          .as_ref()
          .is_some_and(|rt| rt.watch.runs.len() <= 1)
      );
      fn copy<T: Copy>() {}
      copy::<InputMark>();
      Ok(())
    })
    .unwrap();
  }

  /// An error that is no Fatal, for an inner context to fail with.
  fn fatal_free_failure() -> Result<()> { read_budget_error().map(|_| ()) }

  /// The "Mouth is unexpectedly already closed" budget is the conversion's: after a predecessor on the thread spent it
  /// (0906.1883: 10K+), the next conversion's first such error is logged, not a Fatal (`reset_conversion_state`, revST3b).
  #[test]
  fn the_mouth_closed_budget_is_each_conversions() {
    let closing_its_own_mouth = || reading_from_mouth(Mouth::default(), || close_mouth(true));
    let counts = || {
      let c = snapshot_report_counts();
      (c.error, get_status_code())
    };
    initialize_report();
    let failed: Vec<usize> = (0..50)
      .filter(|_| closing_its_own_mouth().is_err())
      .collect();
    assert_eq!(failed, [49], "the 50th is the Fatal");
    assert_eq!(counts(), (10, 3));
    initialize_report();
    assert!(closing_its_own_mouth().is_ok());
    assert_eq!(counts(), (1, 2));
  }

  /// A failed reading context closes its own mouth and those above it, by depth: another of the same name above it (two
  /// `Mouth::default()`, a `\scantokens`'s in a discarded run) is not its own, and the mouth under it stays open. A run
  /// that stopped inside one left its own mouth open, and the next close took the document's.
  #[test]
  fn a_failed_context_closes_its_own_mouths_by_depth() {
    reading_from_mouth(Mouth::default(), || {
      unread(Tokens::new(vec![T_LETTER!("o")]));
      let failed: Result<()> = reading_from_mouth(Mouth::default(), || {
        open_mouth(Mouth::default(), false);
        open_mouth(Mouth::default(), false);
        fatal_free_failure()
      });
      assert!(failed.is_err());
      assert_eq!(read_token()?, Some(T_LETTER!("o")));
      Ok(())
    })
    .unwrap();
  }

  /// The count of open mouths holds the one in reading: with none open on entry, [`open_mouth`] pushes nothing on the stack
  /// and a count of the stack alone left the reader's own mouth open (and everything opened above it down to it). A failed
  /// context leaves as many open as it found: none, or one, or one and a stack.
  #[test]
  fn a_failed_context_leaves_as_many_mouths_as_it_found() {
    let close_all = || {
      while mouth_depth() > 0 {
        close_mouth(true).unwrap();
      }
    };
    close_all();
    for found in 0..3 {
      for opened_above in 0..3 {
        for _ in 0..found {
          open_mouth(Mouth::default(), false);
        }
        assert_eq!(mouth_depth(), found);
        let failed: Result<()> = reading_from_mouth(Mouth::default(), || {
          for _ in 0..opened_above {
            open_mouth(Mouth::default(), false);
          }
          fatal_free_failure()
        });
        assert!(failed.is_err());
        assert_eq!(
          mouth_depth(),
          found,
          "found {found}, opened {opened_above} above"
        );
        assert_eq!(gullet!().runtime.is_none(), found == 0);
        close_all();
      }
    }
  }

  /// Where the input stands ([`read_position`], OD #1648): new with each token a Mouth reads, be it the outer one of a
  /// stack; the same for what the pushback gives, for a new Mouth on the same text, and for a nest past the depth looked at.
  /// The tokens pending are those of every Mouth looked at.
  #[test]
  fn the_read_position_moves_with_a_mouth_and_not_with_a_loop() {
    while mouth_depth() > 0 {
      close_mouth(true).unwrap();
    }
    assert_eq!(read_position(), (0, 0));
    let open_and_read = |text: &str| {
      open_mouth(Mouth::new(text, None).unwrap(), false);
      assert!(read_token().unwrap().is_some());
      read_position().0
    };
    let start = open_and_read("aaaa");
    let outer_read = || read_token().unwrap().unwrap();
    let again = outer_read();
    let (next, _) = read_position();
    assert_ne!(start, next, "the same text, one column on");
    unread_one(again);
    assert_eq!(read_position(), (next, 1), "one token pending");
    outer_read();
    assert_eq!(read_position(), (next, 0), "the pushback stands still");
    unread(Tokens!(T_LETTER!("x"), T_LETTER!("y")));
    open_and_read("b");
    unread_one(T_LETTER!("z"));
    assert_eq!(
      read_position().1,
      3,
      "the outer Mouth's two and the inner's"
    );
    close_mouth(true).unwrap();
    outer_read();
    outer_read();
    let inner = open_and_read("bb");
    close_mouth(true).unwrap();
    assert_eq!(open_and_read("bb"), inner, "a new Mouth, the same places");
    close_mouth(true).unwrap();
    outer_read();
    assert_ne!(open_and_read("bb"), inner, "the outer Mouth has read on");
    while mouth_depth() < POSITION_MOUTHS {
      open_and_read("bb");
    }
    let deep = open_and_read("bb");
    assert_eq!(open_and_read("bb"), deep, "a nest without end");
    while mouth_depth() > 0 {
      close_mouth(true).unwrap();
    }
  }

  /// What [`read_internal_token_full`] tests per count, spelled as it spells them.
  fn is_due(count: u64, limit: Option<u64>, floor: u64) -> bool {
    limit.is_some_and(|limit| count > limit)
      || count & DEADLINE_CHECK_MASK == 0
      || (count > floor
        && (1..=CYCLE_GUARD_DUTY_ON).contains(&((count - floor) & (CYCLE_GUARD_DUTY_PERIOD - 1))))
  }

  /// Runs `reads` counts from `start` as the read does, and fails if a due count takes the fast path. `change` is what
  /// a writer of the limit or floor does at one count: sets them and resets `full_read_at`.
  fn no_due_count_takes_the_fast_path(
    start: u64,
    reads: u64,
    (mut limit, mut floor): (Option<u64>, u64),
    change: Option<(u64, Option<u64>, u64)>,
  ) {
    let mut full_read_at = 0;
    for count in start + 1..=start + reads {
      if let Some((at, new_limit, new_floor)) = change
        && count == at
      {
        (limit, floor, full_read_at) = (new_limit, new_floor, 0);
      }
      if count < full_read_at {
        assert!(
          !is_due(count, limit, floor),
          "count {count} is due and took the fast path (start {start}, limit {limit:?}, floor {floor})"
        );
      } else {
        full_read_at = next_due_read(count, limit, floor);
      }
    }
  }

  /// Around the limit, each multiple of the deadline's period and each window's edges.
  #[test]
  fn a_token_read_skips_only_what_is_not_due() {
    let limits = [
      None,
      Some(0),
      Some(5),
      Some(65_535),
      Some(65_536),
      Some(65_537),
      Some(70_000),
    ];
    let floors = [0, 1, 16_383, 16_384, 65_536, 100_000];
    for start in [0, 16_380, 65_530, 65_535, 131_070] {
      for limit in limits {
        for floor in floors {
          no_due_count_takes_the_fast_path(start, 140_000, (limit, floor), None);
        }
      }
    }
  }

  /// A limit or floor changed mid-run: `set_token_limit`, `scale_token_limit_to_source`, `raise_cycle_guard_activate`.
  #[test]
  fn a_token_read_follows_a_limit_or_floor_changed_mid_run() {
    for at in [1, 2_047, 2_048, 16_385, 65_536, 65_537] {
      for (from, to) in [
        ((Some(1_000_000), 100_000), (Some(70_000), 100_000)),
        ((Some(70_000), 0), (None, 90_000)),
        ((None, 200_000), (Some(at + 3), 200_000)),
        ((None, 200_000), (None, at)),
      ] {
        no_due_count_takes_the_fast_path(0, 140_000, from, Some((at, to.0, to.1)));
      }
    }
  }

  /// The runaway backstop grows with the bytes of EVERY opened source, not
  /// just the driver (source2e.tex: 15 KB over ~2 MB of `.dtx`).
  /// tex.web §444 `scan_int`: a decimal run, `'` octal, `"` hex, and a
  /// first token that is no numeric constant falls through to the internal-
  /// quantity path (§444's "Missing number, treated as zero" when nothing
  /// there is a number either). The decimal test is a non-allocating digit
  /// peek on the token's text (lever E), so the empty-text OTHER token —
  /// which the old vacuous `all(is_ascii_digit)` mis-read as a decimal and
  /// parsed to `i64::MAX` — now takes the missing-number route.
  #[test]
  fn read_normal_integer_arms_follow_scan_int() {
    reset_thread_state();
    initialize_gullet();
    let read = |tokens: Vec<Token>| -> Option<i64> {
      reading_from_mouth(Mouth::default(), || {
        unread_vec(tokens);
        let n = read_normal_integer()?.map(|n| n.value_of());
        // Drain whatever the reader left (an unread non-digit).
        while read_token()?.is_some() {}
        Ok(n)
      })
      .expect("no fatal")
    };
    let other = |s: &str| Token::new(s, Catcode::OTHER);
    assert_eq!(read(vec![other("1"), other("2"), T_SPACE!()]), Some(12));
    assert_eq!(read(vec![other("12"), other("3"), T_SPACE!()]), Some(123));
    assert_eq!(
      read(vec![other("'"), other("1"), other("7"), T_SPACE!()]),
      Some(15)
    );
    assert_eq!(
      read(vec![other("\""), other("F"), other("F"), T_SPACE!()]),
      Some(255)
    );
    assert_eq!(read(vec![other("`"), T_CS!("\\a"), T_SPACE!()]), Some(97));
    let dot = read(vec![other("."), T_SPACE!()]);
    let empty = read(vec![other(""), T_SPACE!()]);
    assert_eq!(
      dot, empty,
      "an empty-text OTHER token is no more a number than `.`"
    );
    assert_ne!(empty, Some(i64::MAX), "never the old fabricated i64::MAX");
  }

  /// A `LATEXML_TOKEN_LIMIT` that is not a number counts as unset where the source size raises the backstop, as
  /// where the backstop starts: the default, raised; a number is kept as given.
  #[test]
  fn a_non_numeric_token_limit_variable_counts_as_unset() {
    let scaled = |value: Option<&str>| {
      initialize_gullet();
      gullet_mut!().token_limit = default_token_limit_for(value);
      scale_token_limit_for(value, 30_000_000);
      gullet_root().borrow().token_limit
    };
    assert_eq!(
      default_token_limit_for(Some("many")),
      Some(DEFAULT_TOKEN_LIMIT)
    );
    assert_eq!(scaled(Some("many")), Some(30_000_000 * 1000));
    assert_eq!(scaled(Some("")), Some(30_000_000 * 1000));
    assert_eq!(scaled(None), Some(30_000_000 * 1000));
    assert_eq!(scaled(Some("5000")), Some(5000));
    assert_eq!(scaled(Some("0")), None);
    initialize_gullet();
  }

  /// Tokens are counted in `u64` on every target (issue 1326: a `usize` 20G default did not compile where `usize` is
  /// 32 bits, and a `usize` count stops short of any limit past `u32::MAX` there): a `LATEXML_TOKEN_LIMIT` past
  /// `u32::MAX` is kept exactly, the count runs past `u32::MAX`, and the backstop trips at the limit.
  #[test]
  fn token_limits_and_counts_past_u32_max_are_exact() {
    const PAST_U32: u64 = 5_000_000_000;
    assert_eq!(default_token_limit_for(None), Some(20_000_000_000));
    assert_eq!(explicit_token_limit(Some("5000000000")), Some(PAST_U32));
    assert_eq!(default_token_limit_for(Some("5000000000")), Some(PAST_U32));
    // (the source's bytes scale the default past `u32::MAX` too: 30M bytes give 30G)
    initialize_gullet();
    gullet_mut!().token_limit = default_token_limit_for(None);
    scale_token_limit_for(None, 30_000_000);
    let scaled: Option<u64> = gullet_root().borrow().token_limit;
    assert_eq!(scaled, Some(30_000_000_000));
    initialize_report();
    let limit = default_token_limit_for(Some("5000000002"));
    let saved = set_token_limit(None);
    restore_token_limit((limit, PAST_U32));
    let tripped = reading_from_mouth(Mouth::default(), || {
      unread(Tokens::new(vec![T_LETTER!("a"); 3]));
      assert_eq!(read_token()?, Some(T_LETTER!("a")));
      assert_eq!(read_token()?, Some(T_LETTER!("a")));
      let progress: u64 = token_progress();
      assert_eq!(progress, PAST_U32 + 2);
      read_token()
    })
    .unwrap_err();
    assert!(matches!(tripped.category, ErrorCategory::TokenLimit));
    assert_eq!(
      tripped.message,
      "Token limit of 5000000002 exceeded, infinite loop?"
    );
    assert!(take_last_resource_fatal().is_some());
    restore_token_limit(saved);
    initialize_report();
    initialize_gullet();
  }

  #[test]
  fn token_limit_scales_with_cumulative_source_bytes() {
    if std::env::var_os("LATEXML_TOKEN_LIMIT").is_some() {
      crate::util::test_skip::skip_this("LATEXML_TOKEN_LIMIT is set");
      return;
    }
    initialize_gullet();
    scale_token_limit_to_source(15_000);
    assert_eq!(
      gullet_root().borrow().token_limit,
      Some(DEFAULT_TOKEN_LIMIT)
    );
    for _ in 0..40 {
      scale_token_limit_to_source(500_000);
    }
    assert_eq!(gullet_root().borrow().token_limit, Some(20_015_000 * 1000));
    // A fresh conversion starts over.
    initialize_gullet();
    assert_eq!(
      gullet_root().borrow().token_limit,
      Some(DEFAULT_TOKEN_LIMIT)
    );
  }
}
