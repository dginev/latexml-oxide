  - **thmtools and fancyref internals are defined.** thmtools provides thm-patch's `\thmt@original@newtheorem` (so
    create-theorem after thmtools defines its theorems), and varioref provides `\@vpageref`, so fancyref's
    `\fref`/`\Fref` print "Section 1" with no error or stray label text.
