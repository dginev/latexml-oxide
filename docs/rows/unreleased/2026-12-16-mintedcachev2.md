## Rows

Residuals of MINTEDCACHEV2 (minted's cache colours from every cache layout).

v0.8.1:

  - MINTEDCACHEOUTDIR — [binding] minted 2's `outputdir=` prefixes its cache path (minted2.sty:80-81, :507); the cache
    reader ignores it (minted 3 rejects the option, minted.sty:259-269). One census paper sets it, in a finalizecache
    variant only (2407.05040); 0
  - MINTEDCACHELASTNUM — [binding] a coloured cache listing does not record its last line number, so a following
    listing with `firstnumber=last` counts from the listing before it (listings sets `LISTINGS_LAST_NUMBER` only in
    its scanner). One cache-shipping census paper uses `firstnumber`; 1
  - MINTEDCACHEESCAPE — [binding] a display whose cached body carries TeX that Pygments passed through unescaped (a
    `mathescape` or `texcomments` comment's `$…$`, an `escapeinside` pair) keeps the listings path, its escape typeset
    but without Pygments' colours; a `\mintinline` under `texcomments`, `mathescape` or a non-empty `escapeinside` does
    so even with no escape in it (all 39 snippets of 2105.13151, `\setminted[prolog]{…mathescape…}`). Colouring around
    the escape needs the comment's TeX digested inside the cached body. 2105.01632, 2409.09376, 2105.13151; 3
  - LSTLINECUTNUMBER — [binding] the listings scanner tests `firstline`/`lastline` against the printed number, which
    starts at `firstnumber`, not against the source line (listings.sty:1557-1567, :1841-1842 `\lst@lineno`): a
    three-line `\begin{lstlisting}[firstnumber=10,lastline=2,numbers=left]` shows no line where pdflatex shows two, and
    `[firstnumber=5,firstline=2]` shows line 1 too (base the same; a minted listing with these keys takes that path); 1
  - MINTEDMATHTWIN — [binding] two listings with the same code, the first plain and the second under `mathescape`, share
    one cache key (`$a^2$` and `\PYGZdl{}a\PYGZca{}2\PYGZdl{}` read alike), and `find_body` tests only the body it
    picks (minted_frozencache.rs `find_body`), so the second shows `$a^2$` as coloured code where pdflatex typesets
    a² (base: math); the same can come from a stale hash-named minted 3 body; fix: decline when any body under the
    key passes TeX; minimal: `\begin{minted}{python}x = 1 # cost $a^2$\end{minted}` then the same under
    `[mathescape]`, with both cached bodies; synthetic; 1
  - MINTEDAUTOGOBBLE — [binding] `autogobble` (minted2.sty:920 `\minted@autogobble`; latexminted's `textwrap.dedent`,
    command_highlight.py:353-354) is not in the cache key, so an indented `autogobble` listing misses its dedented
    body and goes uncoloured (colour only; text right); suspected, not converted; 0

## Closes

- MINTEDCACHEV2 (minted's frozen-cache colours read the cache directory from `cachedir` with minted 2's and 3's
  defaults, the style in force, both layouts and the pre-2.6 `\PYG<style>` prefix; coloured listings keep `linenos`
  numbers; guards `perfect_kernel_batchmintedcachev2::{minted2_cache_in_its_cachedir_colours_the_listing,
  minted2_cache_colours_in_the_style_in_force, minted2_pre_2_6_prefixed_cache_colours_the_listing,
  minted3_cache_in_its_cachedir_colours_in_its_style, minted_cache_declines_a_listing_whose_escape_passes_tex,
  minted_cache_colours_an_escape_character_pygments_escaped, minted_cache_key_drops_the_gobbled_columns,
  mintinline_reads_an_argument_newline_as_a_space_and_hands_a_miss_to_lstinline}`; 2103.00587, 2210.12375, 1604.04591,
  2602.03777, 2105.01632, 2409.09376, 1904.02809, 2402.14485, 2403.16341)
