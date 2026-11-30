  - **After a Fatal, later Errors are ignored, as in Perl.** Once any Fatal is printed, the Errors raised while the
    conversion unwinds and builds what it kept are dropped (Perl's `IGNORE_ERRORS`); before, they were dropped only
    after a resource Fatal or the error cap, so a recursion Fatal could be followed by dozens of `Attempt to end mode`
    Errors. Every Error raised before the Fatal still prints, including one an `\autoref` name raises, unless that
    Fatal is the error cap or a resource Fatal (an Error deferred to the build is then dropped, as before). The Fatal, the status
    and the kept text are unchanged; Warnings still print; a Fatal a script binding catches still lets later Errors
    print. Guard: `perfect_kernel_batchdigfatalmute`.
