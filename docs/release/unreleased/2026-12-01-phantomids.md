  - **A phantom in a box beside a script keeps every formula's references whole.** A box of a math phantom and a
    script on an empty base (`\hbox{$\phantom{\big|}{}^{F}$}X`, `\raisebox{…}{$\vphantom{\prod}{}^{v}$}`) became an
    XMDual its formula's grammar could not read: the formula stayed unparsed, and where the fallback attached the script
    it kept the dual's reference without its target (`Warning:expected:node`, then `Error:expected:id` in
    post-processing). Such a script now stands in the formula as it did in v0.8.0, read the same way, and the phantom is
    drawn beside it where it stood. Guard `perfect_kernel_batchphantom::phantom_beside_a_boxed_script_keeps_its_ids`.
