//! Stub for ascmac.sty — a Japanese LaTeX2e add-on (part of `jsclasses`
//! family) that provides boxed environments such as `{itembox}`,
//! `{screen}`, `{shadebox}`, `{boxnote}` (TeX Live: platex-tools/ascmac).
//!
//! Witness: 2601.09339 (`\usepackage{ascmac, fancybox}` +
//! `\begin{itembox}[l]{title}` body `\end{itembox}`), chemobabel-en/-ja
//! (`{screen}` inside a figure). The boxes are block boxes through
//! `insert_block`; the itembox title is kept as an `ltx:note`.
use latexml_package::prelude::*;

LoadDefinitions!({
  // The four boxed environments are BLOCK BOXES: their body goes through the
  // kernel's `insert_block` (Perl TeX_Box.pool.ltxml insertBlock; as framed.sty
  // and mdframed do), which picks the container the context admits — a
  // `<ltx:block>` inside a `<ltx:figure>`, a `<ltx:para>`-wrapped block in the
  // flow, an inline-block in a picture. The earlier fixed
  // `<ltx:para><ltx:p>#body</ltx:p></ltx:para>` was schema-invalid whenever the
  // box sat in a figure (chemobabel-en/-ja: `\begin{figure}…\begin{screen}`;
  // RUST-ONLY — Perl runs ascmac.sty raw and the content flows as figure
  // panels). Guard: `perfect_kernel_batch56::ascmac_screen_inside_a_figure_is_a_block`.
  // ascmac.sty: `screen` = rounded frame, `shadebox` = shadowed frame,
  // `boxnote` = note frame, `itembox[align]{title}` = frame with a title.
  // The title (set in a box of its own on the frame's top line) is the first piece of the box's content, so that the box
  // is an element that holds both, whatever the content begins with (2401.10137, 2402.10627).
  DefConstructor!("\\lx@ascmac@title{}", sub[document, args, _props] {
    if let Some(Some(title)) = args.first() {
      let role = string_map!("role" => "itembox-title");
      let note = document.insert_element("ltx:note", vec![title], Some(role))?;
      if note.get_first_child().is_none() {
        document.remove_node(note);
      }
    }
  }, mode => "restricted_horizontal", reversion => "");
  DefEnvironment!(
    "{itembox}[] Undigested",
    sub[document, _args, props] {
      document.maybe_close_element("ltx:p")?;
      note_aligned_line_end(document, "env")?;
      if let Some(Stored::Digested(body)) = props.get("body") {
        let mut attrs: HashMap<String, String> = HashMap::default();
        attrs.insert("framed".to_string(), "rectangle".to_string());
        attrs.insert("class".to_string(), "ltx_ascmac_itembox".to_string());
        insert_block(document, body, attrs)?;
      }
      note_aligned_line_end(document, "env")?;
      Ok(())
    },
    after_digest_begin => sub[whatsit] {
      if let Some(title) = whatsit.get_arg(2) {
        let mut title_box = vec![T_CS!("\\lx@ascmac@title"), T_BEGIN!()];
        title_box.extend(title.revert()?.unlist());
        title_box.push(T_END!());
        unread(Tokens::new(title_box));
      }
    },
    mode => "internal_vertical"
  );
  DefEnvironment!(
    "{screen}",
    sub[document, _args, props] {
      document.maybe_close_element("ltx:p")?;
      note_aligned_line_end(document, "env")?;
      if let Some(Stored::Digested(body)) = props.get("body") {
        let mut attrs: HashMap<String, String> = HashMap::default();
        attrs.insert("framed".to_string(), "rectangle".to_string());
        attrs.insert("class".to_string(), "ltx_ascmac_screen".to_string());
        insert_block(document, body, attrs)?;
      }
      note_aligned_line_end(document, "env")?;
      Ok(())
    },
    mode => "internal_vertical"
  );
  DefEnvironment!(
    "{boxnote}",
    sub[document, _args, props] {
      document.maybe_close_element("ltx:p")?;
      note_aligned_line_end(document, "env")?;
      if let Some(Stored::Digested(body)) = props.get("body") {
        let mut attrs: HashMap<String, String> = HashMap::default();
        attrs.insert("framed".to_string(), "rectangle".to_string());
        attrs.insert("class".to_string(), "ltx_ascmac_boxnote".to_string());
        insert_block(document, body, attrs)?;
      }
      note_aligned_line_end(document, "env")?;
      Ok(())
    },
    mode => "internal_vertical"
  );
  DefEnvironment!(
    "{shadebox}",
    sub[document, _args, props] {
      document.maybe_close_element("ltx:p")?;
      note_aligned_line_end(document, "env")?;
      if let Some(Stored::Digested(body)) = props.get("body") {
        let mut attrs: HashMap<String, String> = HashMap::default();
        attrs.insert("framed".to_string(), "rectangle".to_string());
        attrs.insert("class".to_string(), "ltx_ascmac_shadebox".to_string());
        insert_block(document, body, attrs)?;
      }
      note_aligned_line_end(document, "env")?;
      Ok(())
    },
    mode => "internal_vertical"
  );
});
