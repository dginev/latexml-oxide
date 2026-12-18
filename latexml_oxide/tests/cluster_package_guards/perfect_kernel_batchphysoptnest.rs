//! Red/green guards for batch PHYSOPTNEST: physics' `o` arguments are read by the kernel's ltcmd `o` reader, and a
//! runaway keeps its text (OD #1265). The other cases are rows of `guard_rows::parameter_conditional`.
use super::perfect_kernel_batch46::{convert_with, warning_count};

/// The `Error:` lines of a log, from `Error:` on.
fn error_lines(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter_map(|l| l.find("Error:").map(|i| &l[i..]))
    .collect()
}

/// Each `<p>` of `xml`, its text with every formula as `$tex$`.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .split("<p")
    .skip(1)
    .filter(|p| p.starts_with(['>', ' ']))
    .filter_map(|p| {
      let body = &p[p.find('>')? + 1..p.find("</p>")?];
      let mut text = String::new();
      let mut rest = body;
      while let Some(start) = rest.find("<Math ") {
        text.push_str(&rest[..start]);
        let tex = rest[start..].split("tex=\"").nth(1)?.split('"').next()?;
        text.push_str(&format!("${tex}$"));
        rest = &rest[rest.find("</Math>")? + "</Math>".len()..];
      }
      text.push_str(rest);
      Some(text)
    })
    .collect()
}

/// A physics `[…]` that runs away at an extra `}` (`\sqrt{\exp[x\in[0,1[\,]}`, a superscript, a `{\itshape …}`
/// group, an `\mbox` in math; `\sin`, `\dv`): TeX's first two Errors, and the `\par` §395 inserted at the `}` dropped
/// with the salvage, so the formula runs on to its `$` and the sentence after it is text. Before the fix (round 0):
/// 24 Errors, B, D, F, H cut at the `}`, a `\par` left in G's and I's formula.
#[test]
fn batchphysoptnest_extra_brace_runaway_keeps_the_formula_whole() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/parameter-conditional/physics_optional_argument_runaway_extra_brace_in_math.tex"
    ),
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!(
    error_lines(&log),
    [
      // B, D: the `}` closes a math group.
      r"Error:unexpected:} Argument of \opbraces  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \opbraces  was complete",
      r"Error:unexpected:} Argument of \opbraces  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \opbraces  was complete",
      // F: the `}` closes a text group around the formula.
      r"Error:unexpected:} Argument of \opbraces  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \opbraces  was complete",
      // G: the `}` closes an `\mbox` in math.
      r"Error:unexpected:} Argument of \opbraces  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \opbraces  was complete",
      // H, I: the other physics readers, by name.
      r"Error:unexpected:} Argument of \trigbraces  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \trigbraces  was complete",
      r"Error:unexpected:} Argument of \derivative  has an extra }",
      r"Error:unexpected:\par Paragraph ended before \derivative  was complete",
    ],
    "{log}"
  );
  // The unpaired brackets left in H (`\sin`'s power). B's and D's (as F's and G's) now sit inside `\exp`'s fenced
  // argument (physics.sty:290): still unparsed, but silently, as a fence's content is parsed non-strict and reports no
  // failure (Perl MathParser.pm:386-388; parser.rs `reports_failures`), as `(…)` and `{…}` arguments already were.
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_eq!(paragraphs(&xml), [
    r"B $\sqrt{\exp[x\in[0,1[\,]}+y$ two.",
    r"D $x^{\exp[x\in[0,1[\,]}+w$ four.",
    r"F $\exp[x\in[0,1[\,]$ five.",
    r"G $\mbox{$\exp[a[b]$}+y$ six.",
    r"H $\sqrt{\sin[a[b]}(x)+y$ seven.",
    // `{}` and the `\sqrt` group closing after `{f}`: base's reading of `\dv[…]}` (row PHYSDVBRACE).
    r"I ${\sqrt{\derivative[a[b]{}}{f}}{x}+y$ eight.",
    "E after.",
  ]);
}
