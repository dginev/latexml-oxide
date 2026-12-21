  - **`\epsfbox` calls the document's `\epsfsize` hook**, as epsf.tex and epsfig.sty do, with the figure's natural
    size: a `\def\epsfsize#1#2{0.5#1}` scales the figure, and a hook that records the size for later arithmetic no
    longer leaves it at 0 (a cascade of "Illegal \divide by 0" errors ending in a Fatal).
