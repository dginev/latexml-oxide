  - **A Fatal raised in a conditional ends the run**, as in Perl, where a loop printed it millions of times; each
    Fatal line prints once per conversion, and a conditional or expansion left by an error takes its `\if` frame and
    current token with it (Perl's `local`). Guards: the `parameter-conditional` rows and two core unit tests.
