## Rows

v0.8.2:

  - PASSEDINCOPY — [bindings] an aastex 6.x copy that itself passes the option (`\PassOptionsToPackage{table}{xcolor}` before its
    `\RequirePackage{xcolor}`) leaves `\cellcolor` undefined: the binding reads the copy's loads (`require_shipped_packages`),
    not what it passes. RED repro `class-bindings/aastex6_copy_that_passes_table_to_xcolor_red`; no paper seen; 1

## Notes

- EXECOPTIONSNIL stays as it is: it concerns `\CurrentOption`, not the options passed. CLASSCOPYLOADS stays but for aastex 6.x, where xcolor
  and colortbl of the copy are loaded now, and only those.

## Closes

- CAPTIONPASSEDLATE — caption's first full load takes what was passed to it. Guard: the rows of
  `captions-floats/caption_options_passed_between_its_kernel_and_its_load`.
