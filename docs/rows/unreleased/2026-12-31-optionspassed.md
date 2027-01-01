## Rows

v0.8.2:

  - PASSEDINCOPY — [bindings] an aastex 6.x copy that itself passes the option (`\PassOptionsToPackage{table}{xcolor}` before its
    `\RequirePackage{xcolor}`) leaves `\cellcolor` undefined: the binding reads the copy's loads (`require_shipped_packages`),
    not what it passes. RED repro `class-bindings/aastex6_copy_that_passes_table_to_xcolor_red`; no paper seen; 1
  - SCANCONDITIONAL — [loader] the scan of a copy (`require_dependencies_filtered`, as Perl's Package.pm:2767-2813) cannot tell which
    branch of a switch TeX reads. An aastex 6.x copy's colortbl is taken anywhere: `\iftab\usepackage{colortbl}\fi` with the
    switch off too, 1 Error where the paper defines its own `\cellcolor` (0 before aastex 6.x took colortbl from its
    copies). Its `[table]{xcolor}` is taken only at a line TeX surely reads, so 1 Error, as before (0 in TeX and 0.8.0),
    under a switch that is on, in `\AtEndOfClass` or `\AtBeginDocument`, in the braces of `\@ifclasswith{…}{}{…}`, in the
    `\else` of `\ifx\undefinedd\iffalse`, with blanks inside the braces (`{ xcolor }`), and after an escaped
    `\%` in braces. No aastex copy of the census has one; 2410.10526 has the last in another file; 2

LONG_TAIL:

  - SCANENDINPUT — [loader] the scan of a class or package file and the question whether it surely loads a package
    (`surely_loads`) read on after a top-level `\endinput`, where TeX stops. 154 files of the census have a load there, mostly
    sig-alternate copies and usage notes; no effect seen; one line in `code_to_scan`; 1

## Notes

- EXECOPTIONSNIL stays as it is: it concerns `\CurrentOption`, not the options passed. CLASSCOPYLOADS stays but for aastex 6.x, where xcolor
  and colortbl of the copy are loaded now, and only those.

## Closes

- CAPTIONPASSEDLATE — caption's first full load takes what was passed to it. Guard: the rows of
  `captions-floats/caption_options_passed_between_its_kernel_and_its_load`.
