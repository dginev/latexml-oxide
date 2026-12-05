  - **arabtex keeps Unicode Arabic text, in reading order.** Under `\setcode{utf8}`, `\RL`, `\R`, `\<…>` and the
    `arabtext` environments print their characters in logical order inside the paragraph, without the errors LAE's
    font encoding caused or the reversed letters. Guards: `guard_rows::package_bindings` (`arabtex_utf8_*`).
