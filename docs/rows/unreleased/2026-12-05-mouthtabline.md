## Notes

- ENDLINECHAR-RANGE: `\endlinechar` past ±32767 wraps through `i16` (mouth.rs `value_of() as i16`; Perl is right), and
  `\endlinechar=0` counts as inactive (mouth.rs `eol > 0`, as Perl); TeX's test is `<0 or >255`.
