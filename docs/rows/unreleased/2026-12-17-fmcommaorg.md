## Closes

  - FMCOMMAORG (`\author[*,1]{Gemini Team, Google\footnote{…}}` gave two creators, the footnote Google's; 2312.11805,
    ar5iv issue 483): a team leading the line takes the comma pieces after it as its organisation, and authblk's
    `\@author` shows no name label without an `\affil` (OXIDIZED_DESIGN_DIVERGENCES #1316; rows
    `fmw_art_authblk_team_comma_org_*`, `fmw_art_team_comma_*`, `fmw_asce_authblk_labels_no_affil` of
    `perfect_kernel_batchfmwitness::author_segmentation_witnesses`).

## Rows

Residuals found by FMCOMMAORG's probes and its review; each is the same on main (MAIN1362) unless the row says
otherwise.

LONG_TAIL:

  - FMLEDMARKTEAM — [frontmatter] `\author{$^{1}$Gemini Team, $^{2}$Google}` gives a creator with no personname, both
    pieces as affiliations; the PDF prints "¹Gemini Team, ²Google". No witness; 1
  - FMTEAMORGMIDMARK — [frontmatter] `\author{Gemini Team, Google$^{1}$, Mountain View}` gives three creators, "Gemini
    Team", "Google" (mark 1) and "Mountain View"; the PDF prints one line. A mark on a piece before the line's last is a
    person cue (DG 2026-12-17 ruling 2, OXIDIZED_DESIGN_DIVERGENCES #1316), so the team rule does not take it. No
    witness; pending DG's look with the two-piece `Gemini Team, Ann Able$^{1}$` (read as team + affiliation); 1
  - FMEXTAFFILFONT — [frontmatter] an affiliation extended over comma pieces takes the first piece's font for all of
    them: `\author{Ann Able, \textit{University of X}, Germany}` gives `<text font="italic">University of X,
    Germany</text>`, where the PDF sets "Germany" upright; the team rule reaches it too (`Gemini Team, \textit{Google},
    Mountain View`); 1
  - FMEXTAFFILNOTEWARN — [frontmatter] a mark or footnote inside an extended affiliation writes it as plain text with a
    Warning ("span letters differ"): `\author{Ann Able, University of X\footnote{x}, Germany}` W=2; the team rule
    reaches it too (`Gemini Team, Google\footnote{x}, Mountain View`, W 0 → 1); 1
  - ASCEUNLABELLEDNOTE — [binding] ascelike (on authblk) prints authblk's counter label after each unlabelled `\author`
    (`\author{Ann Able}\author{Bob Baker}`: "Ann Able1 and Bob Baker1": `\AB@authlist` holds `\AB@authnote{\AB@note}`,
    the note `\AB@thenote`, authblk.sty:117/:141, and ascelike.cls:411 prints it), and " and " between labelled names;
    we show no mark and an em-space separator. No witness (0 ascelike papers); 1

## Notes

  - AUTHBLKNOAFFILLAST — with no `\affil`, pdflatex prints only the last of several authblk `\author` calls
    (`\AB@author` is overwritten by each, authblk.sty:128 and :168); we and Perl keep every name, the better content.
    Proposal: a settled divergence, or leave it.
