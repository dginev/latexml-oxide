  - **A siunitx unit whose expansion loops stops the conversion**: `\DeclareSIUnit{\lps}{\loopy}` with a looping
    `\loopy`, read by `\SI` or `\si`, raises the loop's Fatal and keeps nothing, as the same loop outside siunitx does.
    The binding discarded the Fatal, so the conversion read on past the loop with its Errors muted, kept a page that
    looked complete, and logged no "not recovering". A number that loops (`\num`, `\numlist`) now stops at its first
    loop instead of running it twice. In published documents this changes only the log of conversions that already kept
    nothing; a unit whose body the emulation still reads wrongly, where LaTeX prints it, can loop and stop the
    conversion. Guards `perfect_kernel_batchsiunitxfatal::siunitx_unit_loop_stops_reading`,
    `perfect_kernel_batchsiunitxfatal::siunitx_si_unit_loop_stops_reading`.
