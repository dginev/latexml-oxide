//! Guards for FULLPAGEWIDTH: fullpage.sty's text width (fullpage.sty:63-72, `\paperwidth` less two margins of 1in or
//! 1.5cm) inside SVG-producing pictures, through the picture page geometry's binding shares (`install_svg_page`,
//! OXIDIZED_DESIGN #99); the HTML flow keeps the class's width. One guard per path: the options' margins in a
//! tikzpicture and a pgfpicture (the hooks); a graphic sized by `\textwidth` in a node, the svg's size (2211.09760 Fig.
//! 1, ar5iv issue 293); the page package loaded last sets the page. Every expected value is pdflatex's (TL 2025),
//! except the text height under `plain`, where the kernel's `\footskip` is 0 (Perl's pool) and only `empty` agrees.

use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

const PRELOAD: Option<&str> = Some("ar5iv.sty");

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/",
      $path
    ))
  };
}

/// Each `KEY=value` measurement of the converted text, in document order (`OUT=`, `TW=`, `LW=`, `TH=`).
fn measures(xml: &str) -> Vec<String> {
  let re = regex::Regex::new(r"\b(OUT|TW|LW|TH)=([0-9.]+pt)").unwrap();
  re.captures_iter(xml)
    .map(|c| format!("{}={}", &c[1], &c[2]))
    .collect()
}

/// fullpage's margins by option, in order of `\ProcessOptions*` (`[cm,in]` is `in`): 469.75502pt for 1in on letter
/// paper, 528.93675pt for 1.5cm, in a tikzpicture and a pgfpicture; 360pt outside them (11pt article's, OD #99). The
/// height is checked where the kernel's head and foot registers do not enter it (`empty`). Red (MAIN1323): 360.0pt in
/// every row, 550.0pt high.
#[test]
fn fullpage_options_set_the_text_width_in_svg_pictures() {
  let tex = repro!("fullpage_text_width_in_svg_pictures.tex");
  for (options, tw, th) in [
    ("", "469.75502pt", None),
    ("[in]", "469.75502pt", None),
    ("[cm]", "528.93675pt", None),
    ("[cm,in]", "469.75502pt", None),
    ("[empty]", "469.75502pt", Some("650.43001pt")),
    ("[cm,empty]", "528.93675pt", Some("709.61174pt")),
  ] {
    let source = tex.replace(
      "\\usepackage{fullpage}",
      &format!("\\usepackage{options}{{fullpage}}"),
    );
    let (log, xml) = convert_with(&source, PRELOAD);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{options}: {log}"
    );
    let got: Vec<String> = measures(&xml)
      .into_iter()
      .filter(|m| th.is_some() || !m.starts_with("TH="))
      .collect();
    let picture = [format!("TW={tw}"), format!("LW={tw}")]
      .into_iter()
      .chain(th.map(|th| format!("TH={th}")))
      .collect::<Vec<_>>();
    let mut want = vec!["OUT=360.0pt".to_string()];
    want.extend(picture.iter().cloned());
    want.extend(picture);
    assert_eq!(got, want, "{options}: {xml}");
  }
}

/// A `\textwidth` graphic in a tikzpicture node is fullpage's width, and the svg the PDF's size: 469.75502pt is 650px
/// at the converter's 100/72.27 px per pt (2211.09760 Fig. 1: the note's anchor and the arrow are placed in cm over
/// it). Red (MAIN1323): `width=360.0pt`, the svg 498.13 x 373.6.
#[test]
fn fullpage_sizes_a_graphic_in_a_tikzpicture() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_with(repro!("fullpage_graphic_in_tikzpicture.tex"), PRELOAD);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let svg = regex::Regex::new(r"<svg:svg [^>]*>").unwrap();
  assert_eq!(
    svg.find_iter(&xml).map(|m| m.as_str()).collect::<Vec<_>>(),
    vec![
      r#"<svg:svg height="487.5" overflow="visible" version="1.1" viewBox="0 0 650 487.5" width="650">"#
    ],
    "{xml}"
  );
  let options = regex::Regex::new(r#"<graphics [^>]*options="([^"]*)""#).unwrap();
  assert_eq!(
    options
      .captures_iter(&xml)
      .map(|c| c[1].to_string())
      .collect::<Vec<_>>(),
    vec!["width=469.75502pt,keepaspectratio=true"],
    "{xml}"
  );
}

/// The page package loaded last sets the picture's page, as its `\textwidth` assignment does in TeX: fullpage after
/// `[margin=2cm]{geometry}` 469.75502pt, geometry after fullpage 500.484pt. Red (MAIN1323): 500.484pt in both orders
/// (fullpage applied nothing).
#[test]
fn fullpage_after_geometry_sets_the_picture_page() {
  let tex = repro!("fullpage_after_geometry_sets_the_picture_page.tex");
  let (geometry_first, fullpage_first) = (
    "\\usepackage[margin=2cm]{geometry}\n\\usepackage{fullpage}\n",
    "\\usepackage{fullpage}\n\\usepackage[margin=2cm]{geometry}\n",
  );
  assert!(tex.contains(geometry_first));
  let swapped = tex.replace(geometry_first, fullpage_first);
  for (source, width) in [(tex.to_string(), "469.75502pt"), (swapped, "500.484pt")] {
    let (log, xml) = convert_with(&source, PRELOAD);
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(
      measures(&xml),
      vec![format!("TW={width}"), format!("LW={width}")],
      "{source}"
    );
  }
}
