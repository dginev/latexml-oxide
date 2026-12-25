//! The resolver's API intake (OXIDIZED_DESIGN_DIVERGENCES #837; the module's rule 10): a frontmatter API call made
//! apart from the blocks — a creator, or a contact by its `label=`, `labelseq=`, leading mark, `\ref` key or
//! `annotate=` run.

use super::*;
use crate::base_utilities::clean_frontmatter_labels;

/// An API call's marked entries as [`Resolver::api`] cuts them ([`item_led_pieces`], else [`mark_led_pieces`]), each
/// with the text it resolves to under `role` (the e-mails and ORCIDs an affiliation's commands declare taken out, as
/// `api` takes them): the writer's map from the entries of one call to their events, and through their spans to the
/// tokens the document queued (FM S2b; read by the emitter, `emitter::emit`).
pub(in crate::base_utilities::frontmatter::observer) fn split_pieces(
  events: &[Event],
  role: &str,
) -> Vec<(String, Vec<Event>)> {
  split_pieces_as(events, events, role)
}

/// [`split_pieces`] of `events`, cut at its items where the reading's own events of the same call, `read`, are
/// ([`item_led_pieces`]): the writer's rehearsal of the content at the flush reads the meanings then, a list's labels
/// perhaps gone (cmpj's `\ukrainianpart` makes `\addr` a bare `\item`, cmpj2.sty:649; 1212.6367).
pub(in crate::base_utilities::frontmatter::observer) fn split_pieces_as(
  read: &[Event],
  events: &[Event],
  role: &str,
) -> Vec<(String, Vec<Event>)> {
  let splits_contacts = matches!(role, "affiliation" | "address" | "altaffiliation");
  let pieces = if item_led_pieces(read).is_empty() {
    mark_led_pieces(events)
  } else {
    list_items(events)
  };
  pieces
    .into_iter()
    .map(|piece| {
      let refs: Vec<&Event> = piece
        .iter()
        .filter(|e| {
          !(splits_contacts
            && e.kind == EventKind::Contact
            && matches!(e.role.as_deref(), Some("email" | "orcid")))
        })
        .collect();
      (events_text(&refs), piece)
    })
    .collect()
}

/// Whether a call is a class's one shared institute (`_share=authors`, not a piece its marks split) holding marks typed by
/// hand after a line's first words, a paper's own (`\affmark{1} City University … \quad \affmark{2} ShanghaiTech University
/// … \\ \affmark{4} …`, 2608.21425): no line or mark of it leads an institute of its own — the one entry, which no class mark requests, the
/// block's whole, as the old split's `marks_pick` left it ("an institute holding marks of its own" is not shared). The
/// class's own `\inst` marks in it (aa's `\institute{\inst{1} Univ X \\ \inst{2} Univ Y}`, 1003.3020) still lead its
/// lines. The reading keeps it whole ([`Resolver::api`]) and the emitter writes it so (`emit::item_call`).
pub(in crate::base_utilities::frontmatter::observer) fn hand_marked_share(
  attrs: &str,
  events: &[Event],
) -> bool {
  // (a mark typed by hand after a line's first words: the line no one institute its leading mark labels — a line each
  // led by its mark, `$^1$Univ A \\ $^2$Univ B` under `\inst{1,2}`, is still read line by line, 1803.02579)
  shares_the_row(attrs)
    && attr_value(attrs, "_markpiece") != Some("true")
    && events.split(|e| e.kind == EventKind::Break).any(|line| {
      line
        .iter()
        .skip_while(|e| e.kind != EventKind::Name)
        .any(|e| e.kind == EventKind::Mark && !is_class_request(e))
    })
}

/// The nest of a creator call's own ink ([`creator_call_pieces`]): inside the `\lx@personname` its call wraps the name in
/// (a Layout event holding the rest, `\lx@add@creator`'s `{\lx@personname{#2}}`), else the call's top.
pub(in crate::base_utilities::frontmatter::observer) fn creator_call_level(events: &[Event]) -> u8 {
  u8::from(events.first().is_some_and(|e| {
    e.kind == EventKind::Layout && e.nest == 0 && e.role.as_deref() == Some("\\lx@personname")
  }))
}

/// The pieces a creator call's own `\and`s cut it into, each holding a name: `\lx@add@creator[role=author]{Ann Able \and
/// Bob Baker}`, a binding handing one whole argument to the API — acmart's `\author` with no comma, quantumarticle's,
/// authblk's and ecai's where their spelling test finds no separator (a macro-held `\and`) — whose `\and`, literal, held
/// in a macro, spelled `\csname and\endcsname`, printed by a wrapper or by an active character, pdflatex parts into two
/// authors (acmart.cls:2726 `\let\and\@typeset@author@line`; 1909.10278, 2501.11185), as the block routes' names line
/// cuts (OXIDIZED_DESIGN_DIVERGENCES #993). `None` for a call it doesn't cut. Only an `\and` at the call's own level, in
/// the name its call wraps (`\lx@personname`, a Layout event holding the rest): one inside a layout container of the name
/// (a `tabular`, a `\parbox`) or a note is that container's. And only where every piece holding ink holds a name: a piece
/// of a note or a contact alone (`Ann Able \and \thanks{…}`) has no creator to hold it, so the call stays whole. The
/// reading's (`Resolver::api`) and the emitter's (`emit::creator_call_cut`), on the same events.
pub(in crate::base_utilities::frontmatter::observer) fn creator_call_pieces(
  events: &[Event],
) -> Option<Vec<&[Event]>> {
  let own = creator_call_level(events);
  let own_and = |e: &Event| e.nest == own && matches!(e.kind, EventKind::Sep(SepKind::And(_)));
  let named = |piece: &[Event]| piece.iter().any(|e| e.kind == EventKind::Name);
  let inked = |piece: &[Event]| {
    piece.iter().any(|e| {
      matches!(
        e.kind,
        EventKind::Name | EventKind::Mark | EventKind::Contact | EventKind::Note
      )
    })
  };
  if !events.iter().any(own_and) || !events.split(own_and).all(|p| named(p) || !inked(p)) {
    return None;
  }
  let pieces: Vec<&[Event]> = events.split(own_and).filter(|piece| named(piece)).collect();
  (pieces.len() > 1).then_some(pieces)
}

/// The pieces a numbered list's `\and`s cut a contact call into (`labelseq=<role>`: llncs's and aa's `\institute{A \and B}`,
/// numbered 1, 2 as the class prints them, llncs.cls:870-885, OD #791), each holding a name or a contact: every `Sep(And)`
/// of the call parts it, under conventions that number by place (`label_sequence`, [`Policy::label_sequence`]). `None`
/// for a call it doesn't cut. The reading's ([`Resolver::api`]) and the emitter's (`emit::labelseq_call_cut`, which writes
/// a call per piece: OXIDIZED_DESIGN_DIVERGENCES #995), on the same events.
pub(in crate::base_utilities::frontmatter::observer) fn labelseq_pieces<'a>(
  attrs: &str,
  events: &'a [Event],
  label_sequence: bool,
) -> Option<Vec<&'a [Event]>> {
  let and = |e: &Event| matches!(e.kind, EventKind::Sep(SepKind::And(_)));
  let pieces = events.split(and).filter(|piece| {
    piece
      .iter()
      .any(|e| e.kind == EventKind::Name || e.kind == EventKind::Contact)
  });
  (attr_value(attrs, "labelseq").is_some_and(|s| !s.is_empty())
    && label_sequence
    && events.iter().any(and))
  .then(|| pieces.collect())
}

impl Resolver {
  /// An empty entry's authors hold its role, as today's attaches the empty contact to them (`annotate=`: the last
  /// author, all, the run of new ones, the last N) — part of today's contact pile too (`distribute_upfront`: amsart's
  /// `\email{}` before the three `\address`/`\email` pairs is a seventh contact, no grid, 1302.1274).
  /// An empty `annotate=run` entry records its run as today's attaches it at once ([`Self::record_run`]): REVTeX 3's
  /// `\address{\begin{minipage}…\pacs{…}\end{minipage}}` after `\author{Ann Able and Bob Baker}`, then `\address{Univ
  /// A}`, gives Univ A to both, as the old driver (review revCR2b P1, `revtex3_minipage_address_first_joins_run_labels`);
  /// hep-ph9810367's `\address{\phantom{ll}}` before its real `\address{MSU…}`, after `\author{He and Yuan}`, gives
  /// the real one to both.
  fn empty_entry_holds_its_role(&mut self, index: usize, annotate: &str, role: &str) {
    let owners = if annotate.starts_with("run") && !self.out.creators.is_empty() {
      self.record_run(annotate, role, false)
    } else {
      self.annotate_owners(annotate, role)
    };
    for &c in &owners {
      self.roles[c].push(role.to_string());
    }
    if !owners.is_empty() {
      self.empty_piled.push((index, role.to_string(), owners));
    }
  }

  /// The authors today's attaches an unlabelled entry of `role` to by its `annotate=` (Perl
  /// Base_Utility.pool.ltxml:520-536): all, the run of new ones, the last N, else the last one; none before any.
  pub(super) fn annotate_owners(&self, annotate: &str, role: &str) -> Vec<usize> {
    let n = self.out.creators.len();
    if n == 0 {
      Vec::new()
    } else if annotate == "all" {
      (0..n).collect()
    } else if annotate == "new" || annotate.starts_with("run") {
      self.new_run(role)
    } else if let Ok(k) = annotate.parse::<usize>() {
      (n.saturating_sub(k)..n).collect()
    } else {
      vec![n - 1]
    }
  }

  /// The authors an `annotate=run[:<cap>]` contact reaches, as `frontmatter_api.rs` records its run: the run of the
  /// contact of the role before it while no author came since (the same count of authors; a `legend`'s the run's whole
  /// extent), else the authors back from the last to one holding the role or made before the last contact of the role
  /// that bounds a run (`run_from`), at most <cap> — and the run recorded for the next. Only a call today's attaches at
  /// once records it: a mark-picked line (`_withsup`) waits for its label, and its run is not taken.
  ///
  /// A new run's walk stops at an author a mark answers once it has reached one no mark answers (`answered`): ANN
  /// ABLE's 1 is answered by `\affil{$^1$Univ A}`, so `\author{ANN ABLE$^1$ and BOB BAKER \affil{$^1$Univ A} \affil{Univ
  /// B}}` gives Univ B to Bob Baker alone, as today's API's walk (`reached_unanswered`) and the authblk rule for the same
  /// print (review rev94a r7 SF2, n/n01). When every author of the run is answered the run is whole (n06, 77n's
  /// authblk/ptephy/opex3 rows). Not a legend's walk, whose mark answers no one (`marker_leads`): the authors it passed
  /// over are its extent, which a legend continuing the run reaches.
  pub(super) fn record_run(&mut self, annotate: &str, role: &str, legend: bool) -> Vec<usize> {
    let n = self.out.creators.len();
    let cap = annotate
      .split_once(':')
      .and_then(|(_, c)| c.trim().parse::<usize>().ok())
      .filter(|c| *c >= 1);
    let (run, extent) = match &self.last_run {
      Some((r, count, run, extent)) if r == role && *count == n => {
        // (a legend within the run leaves its record as it was, as today's: `!(legend && continued)`)
        if legend {
          return extent.clone();
        }
        (run.clone(), extent.clone())
      },
      _ => {
        let answering = self.answering(role);
        let answered = |c: usize| {
          !legend
            && self.out.creators[c]
              .requests()
              .any(|r| answering.contains(r))
        };
        let (mut run, mut passed) = (Vec::new(), Vec::new());
        let mut reached_unanswered = false;
        // (the calls the run holds so far: the cap counts calls, `calls_from`)
        let mut calls = 0usize;
        for c in (0..n).rev() {
          if !run.is_empty() && self.ends_a_run(c, role) {
            break;
          }
          // (the cap, the authors queued when the contact was called, counts `\author` calls, and so ends the run only
          // between two: a line of names the reading parts where the kernel's read welded them is one queued author,
          // every name of the call the run's — `Ann Able$^*$ \\ Bob Baker$^*$ \\ Cat Cole$^\dagger$`, two queued over
          // three names, whose first lost the `\affil`, 2609.33075 —, and so is a list the reading parts at its `\and`s
          // or commas: `\author{Cy Cole}\author{Ann Able \and Bob Baker}\affil{Univ X}` is two queued over three names,
          // all three under Univ X as pdflatex prints them, where a cap counting names gave Cy Cole none, silently)
          let new_call = run.last().is_none_or(|last: &usize| {
            self.out.creators[*last].source != self.out.creators[c].source
          });
          if new_call && cap.is_some_and(|cap| calls >= cap) {
            break;
          }
          if reached_unanswered && answered(c) {
            // (the authors Perl's `new` reaches past here, the run's extent: up to one holding the role, within the cap's
            // calls left)
            passed = self
              .calls_from(
                c,
                run.last().copied(),
                cap.map(|cap| cap.saturating_sub(calls)),
              )
              .take_while(|&c| !self.roles[c].iter().any(|r| r == role))
              .collect();
            break;
          }
          reached_unanswered |= !answered(c);
          run.push(c);
          calls += usize::from(new_call);
        }
        let mut extent: Vec<usize> = run.iter().chain(&passed).copied().collect();
        run.reverse();
        extent.sort_unstable();
        (run, extent)
      },
    };
    self.last_run = Some((role.to_string(), n, run.clone(), extent));
    run
  }

  /// The creators back from `c`, within the first `left` calls (`None`: every call) past the creator `after` (the
  /// one before them in the walk, whose call continues into them uncounted): a creator's call is its `source`, the
  /// queued entry it is read from ([`Self::record_run`]'s cap).
  fn calls_from(
    &self,
    c: usize,
    after: Option<usize>,
    left: Option<usize>,
  ) -> impl Iterator<Item = usize> + '_ {
    let mut source = after.map(|a| self.out.creators[a].source);
    let mut left = left.unwrap_or(usize::MAX);
    (0..=c).rev().take_while(move |&c| {
      let at = self.out.creators[c].source;
      if source != Some(at) {
        if left == 0 {
          return false;
        }
        left -= 1;
        source = Some(at);
      }
      true
    })
  }

  /// The labels the pending entries of `role` answer that a printed mark labels — a block's labelled line, an API
  /// call's leading or `_withsup` mark (a legend so read of an affiliation call too: today's keeps it an affiliation) —,
  /// not a call's `label=`: what today's API's run walk reads as `answering` (`frontmatter_api.rs`; authblk's
  /// `\author[1]{Ann}\author{Bob}\affil[1]{Univ X}\affil{Univ Y}` prints Univ Y under both, 2605.25017).
  fn answering(&self, role: &str) -> Vec<String> {
    self
      .pending
      .iter()
      .filter(|(_, _, assoc)| {
        let marked = assoc.rule.split_whitespace().any(|t| {
          matches!(
            t,
            "ruling1:request" | "api:leading-mark" | "api:withsup-mark"
          )
        });
        marked
          && (assoc.role == role || (assoc.role == "legend" && assoc.rule.contains("api:legend")))
      })
      .flat_map(|(labels, ..)| labels.iter().cloned())
      .collect()
  }

  /// An API call made apart from the blocks.
  pub(super) fn api(
    &mut self,
    index: usize,
    tag: &str,
    role: &str,
    attrs: &str,
    events: &[Event],
    policy: &'static Policy,
  ) {
    // (a creator call its own `\and`s cut, each piece a creator of its own with the call's keyvals: `creator_call_pieces`)
    if tag == "ltx:creator"
      && let Some(pieces) = creator_call_pieces(events)
    {
      for piece in pieces {
        self.api(index, tag, role, attrs, piece, policy);
      }
      return;
    }
    let led_line = self.led_line.take();
    // (the title gives no creator or contact; its marks are requests: aastex's `\title{…\altaffilmark{1}}`, whose
    // `\altaffiltext{1}{Based on observations …}` is the title's note, 0801.1670)
    if tag == "ltx:title" {
      for e in events.iter().filter(|e| e.kind == EventKind::Mark) {
        // (a footnote mark, by the mark it prints: `\title{…\footnotemark[1]}` and its `\footnotetext[1]{…}`,
        // 1111.4983)
        if printed_by_footnotemark(e)
          && let Some(mark) = e.label.as_deref()
        {
          self.title_fn_marks.push(mark.to_string());
        }
        self
          .title_requests
          .extend(mark_labels(e.label.as_deref().unwrap_or("")));
      }
      return;
    }
    // (a publication note gives no creator nor contact of its own, but the e-mail calls it makes are the authors' —
    // A&A's `\offprints{B. Baker, \email{bob.baker@y.org}}`, "Send offprint requests to: B. Baker, e-mail: …",
    // 0711.1152, 0802.0707; placed once every name is read, `answer_document_notes`, with the text the note prints
    // before each, the name it may give. Only an e-mail call, the rehearsal's `\lx@fm@obs@email`: a link the note
    // prints is the note's text, as today's output and TeX keep it — amsart's `\thanks{Correspondence to
    // \href{mailto:carl@z.org}{…}}`, revtex's `\preprint` holding a link (review rev92a_r1 B1) —, and only a
    // binding's: one the document's own `\email` makes (`\renewcommand{\email}[1]{\texttt{#1}}`, a class read raw)
    // prints wherever its definition prints, so it is the note's text too (`EmailMeaning::Own`, the meaning when
    // the note is rehearsed, at the flush, `\maketitle`; review rev92a_r3 B1: 1412.0748, 1809.01965; rev92a_r4 B1))
    // (a note making a creator — amsart's `\thanks{… \author{Bob}\address{Univ B}\email{bob@b.org}}`, 0807.4720, its
    // `EventKind::ApiCall` "ltx:creator" — is digested as Perl's: each contact in it goes to the creator newest when it is
    // digested, `\lx@annotate@frontmatter` (Base_Utility.pool.ltxml:520-531), and no reading of a flush answers one —
    // the first flush's, before that creator exists, gave Ann Bob's e-mail; `emitter::emit`'s pubnote wrapper keeps them)
    if tag == "ltx:pubnote" {
      if events.iter().any(is_creator_call) {
        return;
      }
      let current = self.out.creators.len().checked_sub(1);
      let mut before: Vec<&Event> = Vec::new();
      for e in events {
        if e.kind != EventKind::Contact {
          before.push(e);
          continue;
        }
        let printed = events_text(&std::mem::take(&mut before));
        if e.role.as_deref() != Some("email") || e.meaning == EmailMeaning::Own {
          continue;
        }
        let in_place = e.meaning == EmailMeaning::InPlace;
        let (role, text) = contact_parts(e);
        if role == "email" && !text.is_empty() {
          self.document_emails.push(DocumentEmail {
            assoc: Assoc {
              role,
              text,
              label: None,
              rule: String::new(),
              source: Some((index, e.span)),
              target: link_target(e),
            },
            printed,
            in_place,
            current,
          });
        }
      }
      return;
    }
    // (the role's record before this call, which this contact call updates: the group of names printed since the role's
    // last call, `print_group`)
    let reads = self.role_reads.get(role).copied();
    if tag == "ltx:contact" {
      self.read_role(role);
    }
    // (a class's sole institute under the names, `_share=authors` (llncs's, aa's): with several authors a later line of
    // it printing addresses alone, outside the class's e-mail calls, is an e-mail line of the row, each address read
    // apart and placed as a call's — the old split read the row so (`row_email_calls`, deleted at P27b; OD #901): aa
    // 2506.20360's `\email{guolianglv@sina.com};{chunhuazhu@sina.cn}` gave the second address to the institute's
    // text, which then differed from today's and held the writing back)
    let row_lines;
    let events = if shares_the_row(attrs) && self.out.creators.len() > 1 {
      row_lines = row_address_lines(events);
      &row_lines[..]
    } else {
      events
    };
    let split = self.splitting;
    let withsup = attr_value(attrs, "_withsup") == Some("true");
    // its leading marks (`\affil{$^1$Univ X}`), its `\label`s, its text (`events::leading_marks`)
    let (start, lead_end) = events::leading_marks(events);
    let between_marks = events::between_leading_marks;
    let lead_marks: Vec<&Event> = events[start..lead_end]
      .iter()
      .filter(|e| e.kind == EventKind::Mark)
      .collect();
    let lead: Vec<String> = lead_marks
      .iter()
      .flat_map(|e| mark_labels(e.label.as_deref().unwrap_or("")))
      .collect();
    // (marks a `\footnotemark` printed: what a name's footnote mark answers — the same print, `mark:footnote`, 1607.07280)
    let lead_footnote =
      !lead_marks.is_empty() && lead_marks.iter().all(|e| printed_by_footnotemark(e));
    let keys: Vec<String> = events
      .iter()
      .filter(|e| e.kind == EventKind::Layout && e.role.as_deref() == Some("label"))
      .filter_map(|e| e.label.clone())
      .map(|key| s!("ref:{key}"))
      .collect();
    // (its Contact events, an `\email` inside an `\institute` entry, are contacts of their own, with the entry's owners;
    // an address it prints as text stays in its text here — `strip_addresses` split them off at this point and disagreed
    // with 66 + 52 papers of the 5,000 —, taken out once every name is read, by the chain, where the writer can cut
    // today's entry the same: `Resolver::take_out_entry_addresses`, brief 95c)
    // (an entry of another role — an `\email`, a `\thanks` contact — is its declared role whatever it holds: a
    // `mailto:` link inside an `\email` is the e-mail, review revfms2a2 finding 10, 2506.17875)
    let splits_contacts =
      tag != "ltx:creator" && matches!(role, "affiliation" | "address" | "altaffiliation");
    // (only its e-mails and ORCIDs: a link inside an affiliation is its text, as today's — `\href{…}{Institut Langevin},
    // \href{…}{ESPCI Paris}`, 2609.39586; `Stardust Labs, Ness Ziona, Israel; \url{https://www.stardust-initiative.com}`,
    // 2605.14947; 2308.00495, 2111.07288)
    // (the contacts its commands declare, `\email`, `\orcid`: a link is text there, an e-mail address or an ORCID
    // record it points to too — amsart's `\address{… \\ \href{mailto:…}{…}}`, 2408.13873, 2305.04702)
    // (and an ORCID inside an e-mail call, another kind of contact: `\email{giulio.pascale@unina.it \orcidlink{…}}`,
    // 2402.04675 — the e-mail read "giulio.pascale@unina.it0000-0003-1680-3425")
    let split_out = |e: &Event| {
      e.kind == EventKind::Contact
        && ((splits_contacts && matches!(e.role.as_deref(), Some("email" | "orcid")))
          || (tag != "ltx:creator" && role == "email" && contact_parts(e).0 == "orcid"))
    };
    let refs: Vec<&Event> = events
      .iter()
      .enumerate()
      .filter(|&(at, e)| !split_out(e) && !((start..lead_end).contains(&at) && between_marks(e)))
      .map(|(_, e)| e)
      .collect();
    let text = events_text(&refs);
    if splits_contacts {
      let lined = events_lined_text(&refs);
      if lined.contains('\n') {
        self.lined.push((index, text.clone(), lined));
      }
    }
    // (its lines' own marks: no joint line shares it, `share_call_lines`)
    let marked_lines = splits_contacts && lines_marked(events);
    let role_owned = contact_role(Some(role), &text);
    let role = if tag == "ltx:contact" {
      role_owned.as_str()
    } else {
      role
    };
    let inner: Vec<Assoc> = events
      .iter()
      .filter(|e| split_out(e) && !contact_parts(e).1.is_empty())
      .map(|e| Assoc {
        role:   contact_parts(e).0,
        text:   contact_parts(e).1,
        label:  None,
        rule:   String::new(),
        source: Some((index, e.span)),
        target: link_target(e),
      })
      .collect();
    if tag == "ltx:creator" {
      // (its contacts are its name's text: Perl's `\lx@add@author[]{}` digests the whole call into the personname,
      // `{\lx@personname{#2}}` (Base_Utility.pool.ltxml:585-589), as off writes it — an `\email` the document defines
      // inside an authblk `\author{Craig Rae \email{craig@x.org}}` prints in the name, never a contact beside it (review
      // revG5 2: one as a contact wrote the address twice); a link is the name's text too, `\href{https://orcid.org/…}
      // {\usebox{\orcid} Nils~Bochow}`, 2507.22485)
      // (its `annotations=`, and the marks its name shows — ruling 1: `\author{Ann Able$^{1}$}` under acmart requests
      // 1, as a block's names line reads it; 2202.06129's shape)
      // (the class's own: its `annotations=` and the marks its request commands made)
      let marks: Vec<NameMark> = attr_value(attrs, "annotations")
        .into_iter()
        .flat_map(|l| l.split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|label| NameMark::new(label.to_string(), MarkBy::Class, None))
        .chain(
          events
            .iter()
            .filter(|e| e.kind == EventKind::Mark)
            .flat_map(|e| {
              let by = if is_class_request(e) {
                MarkBy::Class
              } else {
                MarkBy::Hand
              };
              mark_labels(e.label.as_deref().unwrap_or(""))
                .into_iter()
                .map(move |label| NameMark::new(label, by, e.span))
            }),
        )
        .collect();
      if !text.is_empty() {
        let start = self.out.creators.len();
        let made = self.new_creator(text, "api:creator", index, marks, index);
        // (the call's nested notes are its creator's: Perl's `\lx@add@author[]{}` digests the whole call into its
        // `ltx:creator`, `{\lx@personname{#2}}` — "the name can contain much more than just the name"
        // (Base_Utility.pool.ltxml:585-589) —, so a `\thanks` there is a note of that creator; the reading attaches
        // it, and the emitter writes it with the creator (2505.09041's `\author{Craig M$^{\mathrm{c}}$Rae\thanks{…}}`,
        // lost by the emitter before this))
        for event in events.iter().filter(|e| e.kind == EventKind::Note) {
          self.note(index, event, Some(made), "note:adjacent");
        }
        if policy.thenote || self.thenote_document {
          self.thenote_author(
            start,
            attr_value(attrs, "annotations").is_some_and(|l| !l.is_empty()),
          );
        }
      }
      return;
    }
    let note = tag == "ltx:note";
    let role = if role.is_empty() { "contact" } else { role };
    // (authblk: every `\affil` makes the next `\author` step the counter; a label shows the marks)
    // (a raw class's store is no `\affil`, whatever class loaded authblk beside it: `\institute{$^{1}$ MiLM Plus …\\ $^{2}$
    // Xi'an …}`, xiaomi.cls, sets `\AB@affillist` nothing, so no note prints; its labels made Feng Xie$^{2*}$, last of the
    // `\author` call, request entry 1 too, 2610.36456)
    let thenote_affil = (policy.thenote || self.thenote_document)
      && role == "affiliation"
      && attr_value(attrs, "_store").is_none();
    if thenote_affil {
      self.thenote.newaffil = true;
      self.thenote.affil = true;
      if attr_value(attrs, "label").is_some_and(|l| !l.is_empty()) {
        self.thenote.labelled = true;
      }
    }
    // (a contact printing nothing is no contact: `\IEEEauthorblockA{\\}` — but today's attaches it all the same, so the
    // authors it reaches hold its role and a later `annotate=new` entry's run stops at them: revtex's `\noaffiliation`
    // under the ADMX Collaboration, 1804.05750; an empty `\affiliation{}` before the marked one, 1507.03321)
    if text.is_empty() && inner.is_empty() && !note {
      if !split && attr_value(attrs, "label").is_none_or(str::is_empty) {
        self.empty_entry_holds_its_role(index, attr_value(attrs, "annotate").unwrap_or(""), role);
      }
      return;
    }
    // a class's `\institute{A \and B}` list numbered by its `\and`s (`labelseq=`: llncs.cls:870-885, OD #791): each
    // piece an entry of its own, numbered in turn
    if let Some(pieces) = labelseq_pieces(attrs, events, policy.label_sequence) {
      for piece in pieces {
        self.api(index, tag, role, attrs, piece, policy);
      }
      return;
    }
    // (one numbered entry whose every line a mark leads — `\institute{\inst{1} Univ X \\ \inst{2} Univ Y}`, the one entry
    // the class numbers with no `\and` (aa class D of the stage-6 gate study, 1003.3020, 0904.2180): each line its own
    // entry, labelled by its mark as a leading mark labels one, not the whole by the class's number — `line_led_pieces`)
    let hand_marked_share = hand_marked_share(attrs, events);
    if !split
      && !hand_marked_share
      && tag != "ltx:creator"
      && policy.label_sequence
      && attr_value(attrs, "labelseq").is_some_and(|s| !s.is_empty())
      && attr_value(attrs, "label").is_none_or(str::is_empty)
    {
      let lines = line_led_pieces(events);
      if !lines.is_empty() {
        // (the class's number is taken all the same: an entry after it keeps its own)
        let seq = attr_value(attrs, "labelseq").unwrap_or("");
        match self.sequence.iter_mut().find(|(r, _)| r == seq) {
          Some((_, n)) => *n += 1,
          None => self.sequence.push((seq.to_string(), 1)),
        }
        let unnumbered = without_key(attrs, "labelseq");
        self.splitting = true;
        for line in lines {
          self.api(index, tag, role, &unnumbered, &line, policy);
        }
        self.splitting = false;
        return;
      }
    }
    // (a list each of whose items holds its own `\label`: each item an entry, keyed by it, `api:ref-label`)
    if !split && tag != "ltx:creator" {
      let items = item_led_pieces(events);
      if !items.is_empty() {
        self.splitting = true;
        for item in items {
          self.api(index, tag, role, attrs, &item, policy);
        }
        self.splitting = false;
        return;
      }
    }
    // an entry of several marked entries (`\affiliation{$^{*}$Univ A,\\$^{+}$Univ B}`): each entry by its own leading
    // mark, as ruling 1 reads the marks (cond-mat0510562, 1612.09425, 1809.03738, hep-ph0408045, 2509.08362,
    // 1506.00848: the whole went to the first mark's carriers) — a block a binding's fail-safe sent to the block
    // unread (`_unsplit=true`: REVTeX's `group_or_marked_affiliation`, its leading mark one the binding does not see,
    // `\( ^{1} \)Univ A \\ \( ^{2} \)Univ B`) too, its pieces by their own marks, not by that label
    let unsplit = attr_value(attrs, "_unsplit") == Some("true");
    if !split
      && tag != "ltx:creator"
      && (unsplit || attr_value(attrs, "label").is_none_or(str::is_empty))
      && attr_value(attrs, "labelseq").is_none_or(|s| s.is_empty() || !policy.label_sequence)
    {
      let pieces = mark_led_pieces(events);
      if !pieces.is_empty() {
        let unlabelled = without_key(&without_key(attrs, "label"), "_unsplit");
        let attrs = if unsplit { unlabelled.as_str() } else { attrs };
        self.splitting = true;
        for piece in pieces {
          self.api(index, tag, role, attrs, &piece, policy);
        }
        self.splitting = false;
        return;
      }
    }
    // (a class whose `\and` prints the word: the entry's text holds it, `Policy::and_word`)
    if policy.and_word
      && events
        .iter()
        .any(|e| matches!(e.kind, EventKind::Sep(SepKind::And(_))))
    {
      let worded: Vec<Event> = events
        .iter()
        .map(|e| match e.kind {
          EventKind::Sep(SepKind::And(_)) => Event {
            kind: EventKind::Sep(SepKind::Word("and".into())),
            ..e.clone()
          },
          _ => e.clone(),
        })
        .collect();
      self.api(index, tag, role, attrs, &worded, policy);
      return;
    }
    // a contact of a class's address list printed apart from the names (`owner=sequence`, recorded `_sequence=<n>`:
    // jheppub's `\emailAdd`, iopart's `\ead`; OD #805), placed once the whole list is read
    if role == "email" && attr_value(attrs, "_sequence").is_some() {
      let n = self.out.creators.len();
      let group: Vec<usize> = if policy.call_is_group && n > 0 {
        self.last_group()
      } else {
        (0..n).collect()
      };
      let assoc = Assoc {
        role:   "email".into(),
        text:   text.clone(),
        label:  None,
        rule:   String::new(),
        source: Some((index, None)),
        target: None,
      };
      self.sequence_calls += 1;
      let place = attr_value(attrs, "_sequence")
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(self.sequence_calls);
      for address in addresses_in(&text) {
        self
          .sequenced
          .push((address, assoc.clone(), group.clone(), place));
      }
      return;
    }
    warn_whole_entry_of_keyed_parts(index, &keys, &self.out.creators);
    let mut labels: Vec<String> = Vec::new();
    let mut label_rule = "";
    if let Some(label) = attr_value(attrs, "label").filter(|l| !l.is_empty()) {
      // (a label cleaned as a creator call's `annotations=` are, where that is what the names request: Perl's
      // `cleanFrontmatterLabels` on both sides (Base_Utility.pool.ltxml:360-372, `field_notes::FieldCreator::labels`) —
      // `label={\rm Ed Office}` against `annotations={\rm Ed Office}`, both `Ed_Office`; read as marks, its words were
      // marks the name showed, review revLO2 4)
      labels = mark_labels(label);
      let cleaned = clean_frontmatter_labels(label, "");
      if !cleaned.is_empty()
        && cleaned != labels
        && cleaned
          .iter()
          .all(|l| self.out.creators.iter().any(|c| c.requests_label(l)))
      {
        labels = cleaned;
      }
      // (a `\ref{key}` mark asks for the `\label{key}` in the entry: `\altaffiltext{1}{… \label{one}}`, 1411.5744; of an
      // entry holding none, for its label argument, which is that key — elsart.cls:1139 `\label{#1}`, `inst:a` whole, a
      // binding's prefix cut —, no number)
      let references = argument_references(events);
      if !references.is_empty()
        && !labels
          .iter()
          .any(|l| self.out.creators.iter().any(|c| c.requests_label(l)))
      {
        labels = references;
      }
      let answered: Vec<String> = if keys.is_empty() {
        labels
          .iter()
          .flat_map(|l| [Some(l.as_str()), unprefixed(l)].into_iter().flatten())
          .filter(|key| key.contains(char::is_alphabetic))
          .map(|key| s!("ref:{key}"))
          .filter(|key| self.out.creators.iter().any(|c| c.requests_label(key)))
          .collect()
      } else {
        keys.clone()
      };
      for key in answered {
        if !labels.contains(&key) {
          labels.push(key);
        }
      }
      label_rule = "api:label";
    } else if let Some(seq) =
      attr_value(attrs, "labelseq").filter(|s| !s.is_empty() && policy.label_sequence)
    {
      let at = match self.sequence.iter_mut().find(|(r, _)| r == seq) {
        Some((_, n)) => {
          *n += 1;
          *n
        },
        None => {
          self.sequence.push((seq.to_string(), 1));
          1
        },
      };
      // (Perl's label is `CleanLabel($n, $labelseq)`, Base_Utility.pool.ltxml:489: a sequence of the authors, ijcai's
      // `\lx@add@affiliations[labelseq=author]` (ijcai.sty.ltxml:45), is the N-th author's own `author:N`
      // ([`label_owners`]), not a mark's number — kr.sty's `\affiliations` under its names, 2202.05511)
      labels = vec![sequence_label(seq, at)];
      labels.extend(keys.iter().cloned());
      label_rule = "api:labelseq";
    } else if !lead.is_empty() {
      labels = lead;
      labels.extend(keys.iter().cloned());
      label_rule = match (split, lead_footnote) {
        (true, true) => "api:leading-mark api:split-by-marks mark:footnote",
        (true, false) => "api:leading-mark api:split-by-marks",
        (false, true) => "api:leading-mark mark:footnote",
        (false, false) => "api:leading-mark",
      };
    } else if let Some(first) = events
      .iter()
      .find(|e| e.kind == EventKind::Mark && e.label.as_deref().is_some_and(|l| !l.is_empty()))
      .filter(|_| withsup)
    {
      // (a `\lx@affiliation@withsup` line's first superscript is its label wherever it stands, the later ones its text
      // — `\lx@sup@setlabel@affiliation`: `Departments of Physics$^{4}$ and Chemistry$^{5}$, Washington University`
      // goes to the authors marked 4, 0812.4065; `Calle 5 N$^\circ$ 62-00` is labelled ∘, which no one requests,
      // 2106.12584)
      labels = mark_labels(first.label.as_deref().unwrap_or(""));
      labels.extend(keys.iter().cloned());
      label_rule = "api:withsup-mark";
    } else if !keys.is_empty() {
      labels = keys.clone();
      label_rule = "api:ref-label";
    } else if let Some((_, _, _, led)) = led_line.as_ref().filter(|(at, store, led_role, _)| {
      // (a store's line no mark leads, right after one a mark leads: that entry's, run on — a raw class's
      // `\affiliation{$*$Dept, Univ A, \\ City A \\ $\dagger$Lab B, Univ B, \\ City B}`, which the store's binding hands
      // on a line a call (`\lx@add@store@affiliations`, its marks no superscripts), prints "∗Dept, Univ A, City A" and
      // "†Lab B, Univ B, City B": each mark's entry runs on until the next mark, as a block's unmarked line continues the
      // entry above it (`line:continued`) and one call's content is cut at its marks (`mark_led_pieces`) — review rev93a
      // S2: quant-ph0101015's rspublic.cls, whose "London SW7 2BZ" went to every author)
      *at + 1 == index
        && tag == "ltx:contact"
        && led_role == role
        && attr_value(attrs, "_store") == Some(store.as_str())
        && attr_value(attrs, "annotate") == Some("all")
        && !withsup
    }) {
      labels = led.clone();
      label_rule = "api:leading-mark line:continued";
    }
    // (an affiliation entry a symbol leads — a footnote symbol or a mark glyph — whose text names the corresponding
    // author, an equal contribution or an author deceased (an annotation of the same kind, FIDELITY_CHARTER §4, user
    // ruling 2026-11-02) is that legend, a note of the names showing the mark, as a block's labelled line
    // reads it (`labelled_entries`): revtex's `\affiliation{$^1$Dept … \\ $^\star${corresponding author, e-mail:
    // stefano@duke.edu}}` under `Curtarolo$^{1,\star}$` was his affiliation, 0812.1531 — review revfms2a2_7 finding 8;
    // acmart's `\country{$^1$SJTU, $^2$Infinigence-AI, $^*$Equal contributions}`, 2409.11440. Only those: the call
    // declares an affiliation, and an address change is one, and a funding word is an institution's name as often —
    // `$^\dagger$Science \& Finance, Capital Fund Management, 6 Bd Haussmann, …`, 0710.0802)
    // (and only when no piece of it reads as an affiliation — what `is_legend_text`'s funding branch asks of a text, of
    // each name and contact it prints, an address and its label reading as none —, or when it is one piece its marks
    // split an entry into: a legend line nested in an entry holding institutions is no legend of the whole, IEEEtran's
    // `\IEEEauthorblockA{{*Equal Contribution}\\ \IEEEauthorblockA{Tsinghua University} \IEEEauthorblockA{National
    // Supercomputing Center in Wuxi} …}` became one legend note, both institutions out of the affiliation role,
    // 1903.06934 — review revfms2a2_8 finding 2, FM S2a.2 r9; the role change its own tag, `api:legend`; 0812.1531's
    // `corresponding author, e-mail: stefano@duke.edu` and 1902.02631's `These authors contributed equally to this
    // work \\ E-mail: …` stay legends)
    let entry_affiliation = events
      .iter()
      .filter(|e| matches!(e.kind, EventKind::Name | EventKind::Contact))
      .any(|e| is_institution(&e.text));
    let legend = label_rule.starts_with("api:leading-mark")
      && matches!(role, "affiliation" | "address" | "altaffiliation")
      && !labels.is_empty()
      && labels
        .iter()
        .all(|l| !l.is_empty() && !l.chars().any(char::is_alphanumeric))
      && matches!(
        classify_thanks(&text),
        "correspondence" | "contribution" | "deceased"
      )
      && (split || !entry_affiliation);
    let assoc = Assoc {
      role:   if legend { "legend" } else { role }.to_string(),
      text:   text.clone(),
      label:  labels.first().cloned(),
      rule:   String::new(),
      source: Some((index, None)),
      target: None,
    };
    if !labels.is_empty() {
      // (a leading mark of content no `\lx@affiliation@withsup` wraps is ruling 1's reading, not today's: today's
      // attaches the entry where its `annotate=` puts it — what its contact grid sees, `distribute_upfront`)
      let first_pending = self.pending.len();
      // (a two-letter mailbox the entry's own words name spells no one, `ENTRY_MAILBOX`: `ai@` under "AI Lab", review
      // rev100b S3)
      let mailbox = |address: &str| {
        if is_entry_word_mailbox(address, &text) {
          ENTRY_MAILBOX
        } else {
          ""
        }
      };
      // (a class's one institute every author shares unless its `\inst{n}` picks it: `_share=authors`, llncs's
      // `\lx@llncs@institute@sole`, OD #901 — decided once every name is read, `answer_pending`)
      // (not one whose own first line prints an address outside the class's e-mail calls — `… Hamburg, Germany
      // \mailsa`, 1706.02124; `National University of Singapore {\tt \{joxan,…\}@…}` —: that line is no line apart
      // from the institute, so the institute is the block's whole, as the old split's `row_email_calls` left it, its
      // addresses placed by the chain from there — left every author's, the address on the line would be too)
      let first_line_address = events
        .iter()
        .take_while(|e| e.kind != EventKind::Break)
        .any(|e| e.kind == EventKind::Name && e.text.contains('@'));
      let shares = label_rule == "api:labelseq" && shares_the_row(attrs) && !first_line_address;
      for contact in inner {
        // (an e-mail call printing several addresses, a braced group `\email{\{ann,bob\}@x.org}` in an `\institute`
        // entry: each address written out, to the author of the document it spells — `answer_pending`)
        let addresses = written_out(&contact);
        // (a shared entry's call is one unit, as the old split's `row_email_calls` read it: whole where all its addresses
        // go one way, `Resolver::answer_shared_emails`)
        let unit = if shares && !addresses.is_empty() {
          self.row_units.push(contact.clone());
          s!(" row:unit:{}", self.row_units.len() - 1)
        } else {
          String::new()
        };
        if addresses.is_empty() {
          let tag = mailbox(&contact.text);
          self.pending.push((labels.clone(), false, Assoc {
            rule: s!("{label_rule} api:inner-contact{tag}"),
            label: labels.first().cloned(),
            ..contact
          }));
          continue;
        }
        for address in addresses {
          let tag = mailbox(&address);
          self.pending.push((labels.clone(), false, Assoc {
            rule: s!("{label_rule} api:inner-contact ruling3:written-out{tag}{unit}"),
            label: labels.first().cloned(),
            text: address,
            ..contact.clone()
          }));
        }
      }
      let marked = events.iter().any(|e| e.kind == EventKind::Mark);
      // (a store's line a mark leads, or one continuing it: the next unmarked line of the store continues it too)
      if label_rule.starts_with("api:leading-mark")
        && !split
        && !legend
        && tag == "ltx:contact"
        && let Some(store) = attr_value(attrs, "_store").filter(|s| !s.is_empty())
      {
        self.led_line = Some((index, store.to_string(), role.to_string(), labels.clone()));
      }
      if !text.is_empty() {
        self.pending.push((labels, false, Assoc {
          rule: if legend {
            s!("{label_rule} api:legend")
          } else {
            label_rule.to_string()
          },
          ..assoc
        }));
        if let Some(mark) = attr_value(attrs, "_placedbymark") {
          self
            .by_mark
            .push((self.pending.len() - 1, mark.to_string()));
        }
      }
      // (a key its class never prints labels it: no footnote's mark answers it, `answer_pending` — elsarticle's
      // `\address[*]{current address}`, 1108.0201)
      if label_rule == "api:label" && policy.keyed_labels {
        self.keyed.extend(first_pending..self.pending.len());
      }
      if marked && label_rule == "api:labelseq" {
        self
          .marked_entries
          .extend(first_pending..self.pending.len());
      }
      if shares {
        let piece = attr_value(attrs, "_markpiece") == Some("true");
        self
          .shared
          .extend((first_pending..self.pending.len()).map(|at| (at, marked, piece)));
      }
      // (a run today's records for a call it attaches at once — revtex's symbol-led `\affiliation{$^\flat$…}` —, which an
      // unmarked line after it continues: 1303.7097's `\affiliation{CONICET La Plata, …}`, every name's)
      let run = (label_rule.starts_with("api:leading-mark")
        && !withsup
        && attr_value(attrs, "annotate")
          .unwrap_or("")
          .starts_with("run"))
      .then(|| self.record_run(attr_value(attrs, "annotate").unwrap_or(""), role, true));
      if label_rule.starts_with("api:leading-mark") {
        let owners = run.clone().unwrap_or_else(|| {
          self.annotate_owners(attr_value(attrs, "annotate").unwrap_or(""), role)
        });
        // (an `annotate=new` placement reaching only authors that hold the role: its run's stopgap, `RUN_LEFTOVER` — an
        // unrequested `\affil{$^*$ Email: zz@uni.edu}` under `$^{N}$` names, review revZ18l F1)
        // (not a run that is the whole group of names printed since the role's last call, whose place ties the entry to
        // them: `\affil{$^*$ Email: zz@x.org}` after Bob's own `\author` call and `\affil`, review revZ18o R-A)
        let stopgap = attr_value(attrs, "annotate") == Some("new")
          && !owners.is_empty()
          && owners
            .iter()
            .all(|&c| self.roles[c].iter().any(|r| r == role))
          && !self.print_group(&owners, reads);
        for at in first_pending..self.pending.len() {
          if !withsup {
            if stopgap {
              self.stopgap.push(at);
            }
            self.piled.push((at, owners.clone()));
            // (where an unshown label leaves it: the run its declared `annotate=` reached, today's attachment before
            // the label moves it — revtex's `\affiliation{$^{1}$…}` under unmarked names; not a `\lx@affiliation@withsup`
            // line, labelled at once, nor a call declaring no run)
            if !attr_value(attrs, "annotate").unwrap_or("").is_empty() {
              self.annotated.push((at, owners.clone()));
              // (a marked line the binding attached by its group rule, declared at the call: revtex's interleaved
              // group, `queued_group_shares_the_mark`)
              if attr_value(attrs, "_grouped") == Some("true") {
                self.grouped.push(at);
              }
            }
          }
        }
      }
      // (today's call attaches the entry to its `annotate=new` run first and moves it by its label after: the run's
      // authors hold the role, so a later unlabelled entry's run stops at them — revtex's `\affiliation{$^1$Univ A}`
      // under Tiemann, then `\affiliation{Current address: TRUMPF}` under Kahmann alone, 1506.04004)
      // (a mark the entry prints only: an entry labelled by its call, `\address[l1]`, waits for its label alone, as
      // today's — elsarticle, 1712.00945)
      let annotate = attr_value(attrs, "annotate").unwrap_or("");
      if label_rule.starts_with("api:leading-mark")
        && (annotate == "new" || annotate.starts_with("run"))
      {
        for c in run.unwrap_or_else(|| self.new_run(role)) {
          self.roles[c].push(role.to_string());
        }
      }
      // (a call a printed mark labels ends the run of a later unlabelled one at the names before it: it waits for its
      // label, so its owners hold no role yet — IEEEtran's `\IEEEauthorblockA{\IEEEauthorrefmark{1}Univ X}` before
      // `\IEEEauthorblockN{Bob Baker and Cid Cole}\IEEEauthorblockA{Univ Y}`, review rev94a r6 B1; a legend too, as
      // today's — not a call's `label=`, `Resolver::ends_a_run`)
      if label_rule.starts_with("api:leading-mark") || label_rule == "api:withsup-mark" {
        self
          .run_from
          .insert(role.to_string(), self.out.creators.len());
      }
      return;
    }
    if text.is_empty() && inner.is_empty() {
      return;
    }
    let annotate = attr_value(attrs, "annotate").unwrap_or("");
    let n = self.out.creators.len();
    let thenote_rule: String;
    // (whether the entry's carriers are its run's stopgap alone, [`RUN_LEFTOVER`])
    let mut leftover = false;
    // (a note made before any author is the title's: revtex's `\title{…\thanks{…}}`, 1603.01892, 1802.05590,
    // cond-mat0502298 — no creator's, whatever the call's parent; the block's, as today's orphan note, OD #159)
    if n == 0 && (note || role == "thanks") {
      self.attach(
        None,
        Assoc {
          rule: "api:owner:block api:title-note".into(),
          ..assoc.clone()
        },
        note,
      );
      return;
    }
    // (the flush's one shared run: every author's, before it and after it, once every name is read — `answer_pending`, as
    // the old split placed it (`share_row_contacts`, deleted at P27b): cas prints the entry list under the whole row of names, 2506.17280,
    // 2106.02306, 2201.00009, 2207.13923, 2411.19633, 2606.24054; P2 C)
    if self.sole_shared_run && !note && shares_a_run(attrs) {
      let at = self.pending.len();
      self.pending.push((Vec::new(), false, Assoc {
        rule: "api:share:run".into(),
        ..assoc.clone()
      }));
      self.shared.push((at, false, false));
      for contact in inner {
        let at = self.pending.len();
        self.pending.push((Vec::new(), false, Assoc {
          rule: "api:share:run api:inner-contact".into(),
          ..contact
        }));
        self.shared.push((at, false, false));
      }
      return;
    }
    let (owners, rule): (Vec<usize>, &str) = if n == 0 && !annotate.is_empty() {
      // (an annotation of the new authors, or of a number of them, before any creator reaches none, as today's
      // `\lx@annotate@frontmatter@now` counts its parents — revtex collaboration lists declaring every `\affiliation`
      // before the first `\author` to fix their numbering, 2103.04797, 0704.1604 —, so it is an orphan as
      // `relocate_annotations` keeps one: nothing when an author holds the same, else a sole author's, else the
      // block's (`held_before_creators`: 17 of 2103.04797's 188 are no author's and stay under the names; 2401.15779);
      // an unqualified one is the block's, 0709.0811)
      // (a note's rule says so, `api:note`: `held_before_creators` gives it to a sole author as a note)
      self.attach(
        None,
        Assoc {
          rule: if note {
            "api:no-creator owner:block api:note".into()
          } else {
            "api:no-creator owner:block".into()
          },
          ..assoc.clone()
        },
        note,
      );
      for contact in &inner {
        self.attach(
          None,
          Assoc {
            rule: "api:no-creator owner:block api:inner-contact".into(),
            ..contact.clone()
          },
          false,
        );
      }
      return;
    } else if n == 0 {
      (Vec::new(), "api:owner:block")
    } else if annotate == "all" {
      ((0..n).collect(), "api:annotate:all")
    } else if annotate == "new" || annotate.starts_with("run") {
      // (`new`: back from the last author to one holding the role, Perl Base_Utility.pool.ltxml:520-536; `run[:<cap>]`:
      // the same, and a second such contact before any new author the same run's, at most <cap> authors —
      // frontmatter_api.rs `annotate=run`, authblk's `\AB@thenote` group)
      let run_rule = annotate.starts_with("run");
      // (a run continuing the contact's before it is that contact's authors, as printed beside them: no stopgap)
      let continued =
        run_rule && matches!(&self.last_run, Some((r, count, ..)) if r == role && *count == n);
      let run = if run_rule {
        self.record_run(annotate, role, false)
      } else {
        self.new_run(role)
      };
      // (nor a run that is the whole group of names printed since the role's last call: the place ties the entry to
      // them — emulateapj's `\author{Bob Baker$^{2}$}\affil{$^2$Univ B}\affil{Email: zz@x.org}` after Ann's own block
      // prints the address in Bob's, review revZ18o R-A; `print_group`)
      leftover = !continued
        && !run.is_empty()
        && run.iter().all(|&c| self.roles[c].iter().any(|r| r == role))
        && !self.print_group(&run, reads);
      if run_rule && thenote_affil {
        // (its `\AB@thenote`: when the marks show it is the label, `thenote_finish`)
        let tag = s!("thenote:{}", self.thenote.affils.len());
        self
          .thenote
          .affils
          .push((self.thenote.counter, tag.clone()));
        thenote_rule = s!("api:annotate:run {tag}");
        (run, thenote_rule.as_str())
      } else {
        (
          run,
          if run_rule {
            "api:annotate:run"
          } else {
            "api:annotate:new"
          },
        )
      }
    } else if let Ok(k) = annotate.parse::<usize>() {
      ((n.saturating_sub(k)..n).collect(), "api:annotate:n")
    } else if role == "email" && policy.email_owner == EmailOwner::SpelledElseOrder {
      // (the class's list printed apart from the names: placed once the whole list is read, `answer_sequence`)
      let group: Vec<usize> = if policy.call_is_group {
        self.last_group()
      } else {
        (0..n).collect()
      };
      self.sequence_calls += 1;
      for address in addresses_in(&text) {
        self
          .sequenced
          .push((address, assoc.clone(), group.clone(), self.sequence_calls));
      }
      return;
    } else {
      // (the last author's, past the groups its line listed after it: amsart's `\author{Ann Able and the GAPS
      // Team}\email{…}`, Ann's as before, OXIDIZED_DESIGN_DIVERGENCES #459)
      let last = (0..n)
        .rev()
        .find(|&c| !self.listed_group(c))
        .unwrap_or(n - 1);
      (
        vec![last],
        if marked_lines {
          "api:annotate:last api:marked-lines"
        } else {
          "api:annotate:last"
        },
      )
    };
    // (an e-mail call printing several addresses alone — a list, a group, a list sharing the domain: revtex's
    // `\email{seracre, hanaki, jimliu, pszepiet@umich.edu}` after the last `\author`, 0812.3572; `\email{tuhin@…;
    // rajib@…;…}`, 0901.1641; `\email{julioleite,tmariz@fis.ufal.br}` after each author, 1110.2127; `\email{cpotts@…,
    // jdavis@…}`, 2104.11218 — is no evidence of one owner (FIDELITY_CHARTER §4, #420: spelling decides among them):
    // each address the author's it spells, else its call's own author's, as today's places the call (brief 95c G3))
    if tag == "ltx:contact" && role == "email" && !note && !owners.is_empty() && inner.is_empty() {
      let live = self.live();
      let names: Vec<&str> = live
        .iter()
        .map(|&c| self.out.creators[c].name.as_str())
        .collect();
      let spells = |local: &str| spelled_name(&names, &s!("{local}@x.org")).is_some();
      if let Some(addresses) = listed_addresses(&text, &spells) {
        self
          .listed_emails
          .push((addresses, assoc.clone(), owners.clone(), rule.to_string()));
        return;
      }
    }
    let owners: Vec<Option<usize>> = if owners.is_empty() {
      vec![None]
    } else {
      owners.into_iter().map(Some).collect()
    };
    // (several addresses one e-mail call prints, written out: each to the author it spells, else the block's shared
    // creator — decision 3 of 2026-10-22, user rulings 2026-10-20 #4, #8, #10; `answer_pending` for a labelled entry)
    let reached = owners.iter().any(Option::is_some);
    let candidates = self.live();
    let mut kept_inner = Vec::new();
    // (the e-mails inside an affiliation-kind entry are its addresses, in print order, placed by FIDELITY_CHARTER §4's
    // chain over the entry's carriers with the labelled entries' (`answer_inner_emails`) — the chain today's runs at the
    // flush, `insert::link_entry_addresses`, OXIDIZED_DESIGN_DIVERGENCES #956; authblk's `\affil[ ]{\texttt{\{…\}@x}}`
    // under the last author, 2602.21641, 2307.02047: no part of today's upfront grid, which copied them onto every owner)
    let inner = if reached && matches!(role, "affiliation" | "address" | "altaffiliation") {
      let carriers: Vec<usize> = owners.iter().flatten().copied().collect();
      // (an entry of addresses alone is a contact today's attaches all the same, empty, until its e-mails are placed:
      // its carriers hold its role, so a later `annotate=new` entry's run stops at them — IEEEtran's
      // `\IEEEauthorblockA{snbnix@gmail.com}` under each name, 2003.10933, as `empty_entry_holds_its_role`)
      if text.is_empty() && !note {
        for &c in &carriers {
          self.roles[c].push(role.to_string());
        }
        self
          .empty_piled
          .push((index, role.to_string(), carriers.clone()));
      }
      let (emails, others): (Vec<Assoc>, Vec<Assoc>) = inner
        .into_iter()
        .partition(|contact| contact.role == "email");
      // (a two-letter mailbox the entry's own words name spells no one, `ENTRY_MAILBOX`: `ai@` under "AI Lab", review
      // rev100b S3)
      let mailbox = |address: &str| {
        if is_entry_word_mailbox(address, &text) {
          ENTRY_MAILBOX
        } else {
          ""
        }
      };
      let stopgap = if leftover { RUN_LEFTOVER } else { "" };
      for contact in emails {
        let written = written_out(&contact);
        if written.is_empty() {
          let tag = mailbox(&contact.text);
          self.entry_emails.push((
            carriers.clone(),
            Assoc {
              rule: s!("{rule} api:inner-contact{tag}{stopgap}"),
              ..contact
            },
            false,
          ));
          continue;
        }
        for address in written {
          let tag = mailbox(&address);
          self.entry_emails.push((
            carriers.clone(),
            Assoc {
              rule: s!("{rule} api:inner-contact ruling3:written-out{tag}{stopgap}"),
              text: address,
              ..contact.clone()
            },
            false,
          ));
        }
      }
      others
    } else {
      inner
    };
    for contact in inner {
      let addresses = written_out(&contact);
      if addresses.is_empty() || !reached {
        kept_inner.push(contact);
        continue;
      }
      for address in addresses {
        let (owner, tag) = match self.spelled(&address, &candidates) {
          Some(owner) => (Some(owner), "owner:spelled"),
          None => (None, "owner:block"),
        };
        self.attach(
          owner,
          Assoc {
            rule: s!("{rule} api:inner-contact ruling3:written-out {tag}"),
            text: address,
            ..contact.clone()
          },
          false,
        );
      }
    }
    // (the entry itself carries its stopgap, which the emitter writes for the flush's Link step of an address the Kind
    // step takes out of its text: `\affil{Univ C; zz@x.org}` under `$^{N}$` names, `insert::link_entry_addresses`)
    let entry_rule =
      if leftover && !note && matches!(role, "affiliation" | "address" | "altaffiliation") {
        s!("{rule}{RUN_LEFTOVER}")
      } else {
        rule.to_string()
      };
    for owner in owners {
      if !text.is_empty() || note {
        self.attach(
          owner,
          Assoc {
            rule: entry_rule.clone(),
            ..assoc.clone()
          },
          note,
        );
      }
      for contact in &kept_inner {
        self.attach(
          owner,
          Assoc {
            rule: s!("{rule} api:inner-contact"),
            ..contact.clone()
          },
          false,
        );
      }
    }
  }
}

/// The addresses an entry's e-mail contact prints when it prints several (a braced group of local parts before a
/// shared domain, `{ann,bob}@x.org`, or a list): each one written out (ruling 3); none for one address or another role.
fn written_out(contact: &Assoc) -> Vec<String> {
  if contact.role != "email" {
    return Vec::new();
  }
  let addresses = addresses_in(&contact.text);
  if addresses.len() > 1 {
    addresses
  } else {
    Vec::new()
  }
}

/// A shared row entry's events with each Name printing addresses alone on a line after its first one, a line holding
/// nothing else but e-mail calls and separators, an e-mail Contact of its own, the separators between them no text of
/// the entry (`Api::api`'s row lines).
fn row_address_lines(events: &[Event]) -> Vec<Event> {
  let mut out: Vec<Option<Event>> = events.iter().cloned().map(Some).collect();
  let mut line_start = 0usize;
  let mut first_line = true;
  let ends: Vec<usize> = (0..=events.len())
    .filter(|&at| at == events.len() || events[at].kind == EventKind::Break)
    .collect();
  for end in ends {
    let line = &events[line_start..end];
    let prints = line
      .iter()
      .any(|e| matches!(e.kind, EventKind::Name | EventKind::Contact));
    if !first_line && prints {
      let address_only = |e: &Event| e.kind == EventKind::Name && prints_only_addresses(&e.text);
      let rest_is_calls = line.iter().all(|e| {
        address_only(e)
          || matches!(e.kind, EventKind::Sep(_) | EventKind::Layout)
          || (e.kind == EventKind::Contact && e.role.as_deref() == Some("email"))
      });
      if rest_is_calls && line.iter().any(address_only) {
        for slot in &mut out[line_start..end] {
          match slot {
            Some(e) if address_only(e) => {
              e.kind = EventKind::Contact;
              e.role = Some("email".to_string());
            },
            Some(e) if matches!(e.kind, EventKind::Sep(_)) => *slot = None,
            _ => {},
          }
        }
      }
    }
    first_line &= !prints;
    line_start = end + 1;
  }
  out.into_iter().flatten().collect()
}

/// Whether an event of a document note is a creator call the note made ([`EventKind::ApiCall`] "ltx:creator", the
/// rehearsal's `\lx@fm@obs@add`: 0807.4720).
pub(in crate::base_utilities::frontmatter::observer) fn is_creator_call(e: &Event) -> bool {
  e.kind == EventKind::ApiCall && e.role.as_deref() == Some("ltx:creator")
}

/// The contacts of a document note that are the creators' ([`Resolver::api`]'s `ltx:pubnote`): its binding's e-mail
/// calls, which the reading answers, and every contact after a creator call the note made, which its digestion gives
/// that creator — what the content check requires placed, the rest of the note its own text (`placed::content_check`).
pub(super) fn note_owned_contacts(events: &[Event]) -> Vec<&Event> {
  let mut born = false;
  events
    .iter()
    .filter(|e| {
      born |= is_creator_call(e);
      e.kind == EventKind::Contact
        && (born || (e.role.as_deref() == Some("email") && e.meaning != EmailMeaning::Own))
    })
    .collect()
}

/// The labels of an entry's own label argument that holds a `\ref{key}` (`events::LABEL_ARGUMENT`), else none.
fn argument_references(events: &[Event]) -> Vec<String> {
  events
    .iter()
    .filter(|e| e.kind == EventKind::Layout && e.role.as_deref() == Some(events::LABEL_ARGUMENT))
    .filter_map(|e| e.label.as_deref())
    .flat_map(mark_labels)
    .collect()
}

/// The label the `at`-th call of a label sequence `seq` sets (`Resolver::api`'s `labelseq=` reading).
fn sequence_label(seq: &str, at: usize) -> String {
  if seq == "author" {
    s!("author:{at}")
  } else {
    at.to_string()
  }
}

/// The labels the affiliation calls made apart from the blocks set, read as [`Resolver::api`] labels them: a `label=`,
/// the n-th of a `labelseq=` (aa's and llncs's `\institute{A \and B}`, entry n labelled n), each mark leading a piece
/// (`\affiliation{$^1$Univ A}`, an `\address` line).
pub(super) fn affiliation_set_labels(
  inputs: &[Input],
  conventions: &dyn Fn(&str, &str) -> &'static Policy,
) -> Vec<String> {
  let mut policy: &'static Policy = &policy::KERNEL;
  let mut sequence: Vec<(&str, usize)> = Vec::new();
  let mut labels = Vec::new();
  for input in inputs {
    match input {
      Input::Block { binding, hook, .. } => policy = conventions(binding, hook),
      Input::Api { tag, role, attrs, events, .. }
        if tag == "ltx:contact"
          && matches!(role.as_str(), "affiliation" | "address" | "altaffiliation") =>
      {
        if let Some(label) = attr_value(attrs, "label").filter(|l| !l.is_empty()) {
          labels.extend(mark_labels(label));
          labels.extend(argument_references(events));
        } else if let Some(seq) =
          attr_value(attrs, "labelseq").filter(|s| !s.is_empty() && policy.label_sequence)
        {
          let at = match sequence.iter_mut().find(|(r, _)| *r == seq) {
            Some((_, n)) => {
              *n += 1;
              *n
            },
            None => {
              sequence.push((seq, 1));
              1
            },
          };
          labels.push(sequence_label(seq, at));
        } else {
          let pieces = mark_led_pieces(events);
          let pieces = if pieces.is_empty() {
            vec![events.clone()]
          } else {
            pieces
          };
          for piece in &pieces {
            let (start, end) = events::leading_marks(piece);
            labels.extend(
              piece[start..end]
                .iter()
                .filter(|e| e.kind == EventKind::Mark)
                .flat_map(|e| mark_labels(e.label.as_deref().unwrap_or(""))),
            );
          }
        }
      },
      _ => {},
    }
  }
  labels
}

/// The State mapping of the entries [`warn_whole_entry_of_keyed_parts`] counted: once each, whatever flush reads it again.
const COUNTED_ENTRIES: &str = "lx_fm_reading_counted";

/// Count an entry holding several `\label`s placed whole while a name's `\ref` marks request only some of them: no
/// reading cuts it at its labels, so that name holds the others too — cmpj's `\addresses` list (cmpj2.sty:543-555;
/// 1212.6367, 1212.6137, 1603.02437, 2112.09940) where [`item_led_pieces`] does not cut it: a tagged `\item[a]`.
fn warn_whole_entry_of_keyed_parts(index: usize, keys: &[String], creators: &[RCreator]) {
  let mut distinct: Vec<&str> = keys.iter().map(String::as_str).collect();
  distinct.sort_unstable();
  distinct.dedup();
  let partial = |c: &RCreator| {
    let asks = |key: &&str| c.requests().any(|r| r == key);
    distinct.iter().any(asks) && !distinct.iter().all(asks)
  };
  if distinct.len() < 2 || !creators.iter().any(partial) {
    return;
  }
  let labels: Vec<String> = distinct
    .iter()
    .map(|k| k.trim_start_matches("ref:").to_string())
    .collect();
  reading_log(move || {
    let once = s!("{index}");
    if lookup_mapping(COUNTED_ENTRIES, &once).is_some() {
      return;
    }
    assign_mapping(COUNTED_ENTRIES, &once, Some(Stored::Bool(true)));
    Warn!(
      "unexpected",
      "frontmatter",
      s!(
        "The frontmatter reading places an entry holding {} label targets ({}) whole: each name whose reference requests \
         one of them holds them all",
        labels.len(),
        labels.join(", ")
      )
    );
  });
}
