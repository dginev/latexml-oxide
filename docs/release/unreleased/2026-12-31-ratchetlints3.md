  - **Three source ratchets in `tools/lint.sh`**: a `thread_local!` cell says how long it lives, an `ltx_` class token
    with a variable part is made by one helper, a property is never unwrapped; each has a baseline that only shrinks.
    A whatsit without a `font` property is sized with the current font instead of panicking.
