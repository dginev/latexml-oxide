//! LOOPFN: the pushback limit's Fatal says where the input stood. The footnote mark's loop itself is guarded by the
//! `% row:` lines of `boxes-groups/footnote_mark_size_command_*.tex`.
use latexml::util::test::convert_with;

/// The line after `Fatal:Timeout:PushbackLimit` is the location line of other diagnostics, at the looping macro's
/// line (14 papers of one loop could not be told apart by their logs: 1205.4738, 1012.3597, 2609.00188).
#[test]
fn pushback_limit_fatal_names_its_source_line() {
  let tex = r"\documentclass{article}
\def\loopy{\loopb x}\def\loopb{\loopy y}
\begin{document}
Before.

\loopy
\end{document}
";
  let (log, _xml) = convert_with(tex, Some("[pushbacklimit=200000]latexml.sty"));
  let mut lines = log.lines().skip_while(|line| !line.starts_with("Fatal:"));
  assert_eq!(
    lines.next(),
    Some("Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?"),
    "{log}"
  );
  let location = lines.next().unwrap_or_default();
  assert!(
    location.starts_with("\tat ") && location.contains("line 6 col"),
    "{location:?}\n{log}"
  );
}
