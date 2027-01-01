## Rows

v0.8.2:

  - PASSEDINCOPY — [bindings] an aastex 6.x copy that itself passes the option (`\PassOptionsToPackage{table}{xcolor}` before its
    `\RequirePackage{xcolor}`) leaves `\cellcolor` undefined: the binding reads the copy's loads (`require_shipped_packages`),
    not what it passes. RED repro `class-bindings/aastex6_copy_that_passes_table_to_xcolor_red`; no paper seen; 1
  - SCANCONDITIONAL — [loader] the scan of a copy (`require_dependencies_filtered`, as Perl's Package.pm:2767-2813) cannot tell which
    branch of a switch TeX reads: an aastex 6.x copy's `\iftab\usepackage{colortbl}\fi` is loaded with the switch off too, and
    1 Error follows where the paper defines its own `\cellcolor` (none before aastex 6.x took colortbl from its copies); its
    `\iftab\usepackage[table]{xcolor}\fi` is not taken with the switch on, 1 Error, as before. No paper seen; 2

## Notes

- EXECOPTIONSNIL stays as it is: it concerns `\CurrentOption`, not the options passed. CLASSCOPYLOADS stays but for aastex 6.x, where xcolor
  and colortbl of the copy are loaded now, and only those.

## Closes

- CAPTIONPASSEDLATE — caption's first full load takes what was passed to it. Guard: the rows of
  `captions-floats/caption_options_passed_between_its_kernel_and_its_load`.
