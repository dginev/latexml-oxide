## Rows

Residuals found by MINTEDKEYS's probes (pdflatex TL 2025, `\usepackage[verbatim]{minted}`, no shell escape).

v0.8.1:

  - MINTEDSTEPNUMBER — [binding] fancyvrb's `stepnumber=n` numbers the lines whose number is a multiple of n
    (fancyvrb.sty:1049), listings every n-th from the first; minted's `stepnumber` is dropped unless
    `stepnumberfromfirst` (listings' reading): `\begin{minted}[linenos,stepnumber=2]{python}` over four lines numbers
    1 2 3 4, pdflatex 2 and 4. Fix shape: a fancyvrb counting mode in listings' `lst_do_number`; 1
  - MINTEDNUMBERBLANK — [binding] fancyvrb's `numberblanklines=false` leaves a blank line uncounted
    (fancyvrb.sty:1028-1038), listings counts it; dropped: `[linenos,numberblanklines=false]` over `a = 1`, a blank
    line, `b = 2` numbers 1 2 3, pdflatex 1, none, 2. Same fix as MINTEDSTEPNUMBER; 1
  - MINTEDLABELKEY — [binding] fancyvrb's `label={Code}` prints "Code" in the top rule of a `frame=lines`/`single`
    listing (fancyvrb.sty:833); dropped, as listings' `label` is a `\label`: `[frame=lines,label={Code}]` prints
    "a = 1", pdflatex "Code a = 1". Fix shape: map it to listings' `title`, with fancyvrb's `[top]bottom` form; 1
  - MINTEDLSTSETBG — [binding] a document's `\lstset{backgroundcolor=\color{yellow}}` colours the first listing after
    it, a minted one included, and no listing after that: `LISTINGS_BACKGROUND` is global and cleared at its first use
    (listings_sty.rs `\lst@@@set@background`); pdflatex colours every `{lstlisting}` and no minted listing
    (lstmisc.sty:1358 `\def\lst@bkgcolor{#1}`, local). Fix shape: the background as a scoped listings key, then
    `backgroundcolor={}` in `MINTED_LST_RESET`; 2
  - MINTDISPLAY — [binding] `\mint{python}|x = 1|` is a one-line display in minted (numbered under `linenos`), an
    inline `\lstinline` here: `\setminted{linenos} A \mint{python}|x = 1| B` prints "A x = 1 B" in one paragraph,
    pdflatex "A", a displayed "1 x = 1", "B"; 1
  - MINTEDFONTSIZE — [binding] minted's `fontsize=\small` (and `fontfamily`/`fontseries`/`fontshape`) is dropped;
    listings would carry it as `basicstyle`, which a document's own `\lstset{basicstyle=…}` also sets; 1

  - MINTINLINEBG — [binding] an inline minted snippet's `bgcolor` (`\mintinline[bgcolor=yellow]`, `\setmintedinline`,
    `\mint[…]`) is not drawn: listings keeps a background in a global the next display listing takes, so the inline
    path sets none (`minted_options_as_listings`); pdflatex fills the snippet. Perl's `\lstinline` draws none either
    (listings.sty.ltxml:965-966 `\lst@@@set@background` skips `LISTINGS_INLINE`). Fix shape: a background on the inline
    `ltx_lstlisting` text, with MINTEDLSTSETBG's scoped background; 1
  - MINTEDHIGHLIGHTLINES — [binding] fvextra's `highlightlines={2}` (and `highlightcolor`) shades the listed lines;
    dropped: `\begin{minted}[highlightlines={2}]{python}` over two lines prints no shade, pdflatex line 2 on a yellow
    band (fvextra.sty `highlightlines`). Fix shape: a class or background on the listed `ltx_listingline`s; 1
  - MINTEDFORMATCOM — [binding] fancyvrb's `formatcom=\color{red}` runs before the listing (fancyvrb.sty:605), so its
    font or colour applies to every line; dropped (2602.03777's `formatcom=\shellfgcolor`). Fix shape: run it in the
    listing's group, as listings' `basicstyle`; 1
  - MINTEDSPACECOLOR — [binding] fvextra's `space=`, `spacecolor=` and `tabcolor=` (fvextra.sty:2168-2184) change the
    visible-space and tab symbols under `showspaces`/`showtabs`; dropped, listings' ␣ printed. Synthetic; 1
  - MINTEDREFLABEL — [binding] fancyvrb's `reflabel=<key>` labels the listing for `\pageref`; dropped, so
    `[reflabel=code1]` then `See page \pageref{code1}.` gives an empty `<ref labelref="LABEL:code1"/>`, pdflatex
    "See page 1.". Synthetic; 1
  - MINTEDESCAPEUNKNOWNLANG — [binding] in a minted language listings has no definition for (a Pygments lexer listings
    lacks: `pasp`, `coq`), no comment is known, so `mathescape`'s `$…$` in a comment prints as code: 2308.02944's
    `#query digit(0, 4). % $\mathbb{P}($digit(1, 4)$)$` (5 formulas MAIN1353 drew with listings' reading, which made
    2402.14485's Coq `Commute $0 -=> … $0)` math and an Error). Fix shape: comment delimiters for the Pygments lexers
    arXiv uses, or the frozencache's `\PYG{c…}` spans; 2

  - MINTEDPREPROCMATH — [binding] a C preprocessor line is a comment to Pygments (`Comment.Preproc`), so `mathescape`
    draws its `$…$`; listings marks only the directive keyword, so the `$` stays code under `lx@pygments`:
    `\begin{minted}[mathescape]{c}` over `#define K $k$` prints `$k$`, pygmentize `\PY{c+cp}{define K $k$}` (k math;
    MAIN1353 drew it). Fix shape: under `lx@pygments`, the rest of a directive line reads its escapes as a comment.
    Synthetic; 1
  - MINTINLINEPYG — [binding] minted's style macros (`\PYG`, `\PYGZdq`, …) are defined for a display's escape only, so
    pasted Pygments output in a `\mintinline`/`\mint` escape is undefined: `\mintinline[escapeinside=||]{python}{x =
    |\PYGZdq{}| + 1}` gives an Error and prints `\PYGZdq`; Pygments prints `x = " + 1`. Fix shape:
    `\minted@styledeffallback` in the inline listing's group as in the display's. Synthetic; 1
  - LSTTEXCLSPACE — [binding] under listings' `texcl` (and minted's `texcomments`) the space after the comment
    character is dropped: `\begin{lstlisting}[language=Python,texcl]` over `x = 1 # $\gamma$ \textbf{b}` prints
    `#γ b`, pdflatex `# γ b` (as Pygments' `\PYZsh{} $\gamma$`); Perl alike. Synthetic; 1
  - MINTEDMATHUNBALANCED — [binding] an unbalanced `$` in a `mathescape` comment opens math that runs past the line
    end and eats the next line: `\begin{minted}[mathescape]{python}` over `x = 1 # costs $5` and `y = 2 # and $z$`
    gives one line `x = 1 # costs [M:5y=2#and]z` and 2 Errors; Pygments keeps the math in the line's `\PY` group, so
    the next line stays. Pre-existing (MAIN1353 alike). Synthetic; 1
  - HALLOWEENTEXATTR — [binding] halloweenmath's `\ghost` (and its siblings) put their internals
    (`\lx@pic@polyline`, `\mathchoice` branches) in `tex=`, where BM's reversion rule wants the user's macro
    (2411.16612: 62 on MAIN1353, 79 with minted escapes run). Fix shape: a halloweenmath binding reverting its
    user-level commands; 1
  - MINTEDFIRSTAFTERLAST — [binding] `firstline` past `lastline`: fancyvrb prints from `firstline` on, listings
    nothing: `\begin{minted}[firstline=3,lastline=2]{python}` over three lines prints none, pdflatex the third.
    Synthetic; 1
  - MINTEDAUTOGOBBLEV3 — [binding] `autogobble` with `firstline`/`lastline` follows minted 2 (the shown lines dedented
    apart, minted2.sty:950-954); minted 3 dedents the whole body before fancyvrb cuts (latexminted
    command_highlight.py:354; `VerbatimBuffer` resets the cut, fvextra.sty:1639-1643), so under TeX Live 2025+ a cut
    that drops the least-indented lines keeps the shown lines' indent. Fix shape: per-version internals behind one
    dispatch on the loaded minted version (BM 2026-12-17, as zref-clever). Synthetic, no A/B paper; 1
  - MINTEDFIRSTLINEMACRO — [binding] `firstline=\fl` (a macro) cuts in listings but `minted_autogobble` reads it as
    unset (`.parse::<usize>()`), so the shown lines keep their indent where minted 2 (`\numexpr`, fancyvrb.sty:160)
    dedents them. Fix: expand the value before parsing. Synthetic; 1

## Closes

- MINTEDKEYSWARN, MINTEDLINENOS, INPUTMINTEDOPTS, MINTINLINEOPTS, MINTEDSHOWSPACESLEAK, NEWMINTOPTS, SETMINTEDIGNORED
  (minted's own keys map to listings' keys of the same output or are dropped without a Warning, `linenos` numbers the
  lines, and the options of `\setminted`, `\inputminted`, `\mint`, `\mintinline` and `\newmint` commands apply; a
  document's `\lstset` stays out of minted listings; guards `perfect_kernel_batchmintedkeys`,
  `perfect_kernel_batchenvtrk2::minted_ignores_the_document_showstringspaces`; 2112.05682, 2103.00587, 2111.00655;
  2104.01661's `\setminted{escapeinside=||}` sets its three line labels)
