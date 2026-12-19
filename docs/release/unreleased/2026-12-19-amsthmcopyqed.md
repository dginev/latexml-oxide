  - **A class's own proof code runs for its effects under amsthm's proof.** A class copy of amsthm's `{proof}` that the
    binding keeps out still has its begin and end code run, so what it saves and restores (asl.cls's
    `\oldqedsymbol`) is defined in each proof, instead of an "undefined \oldqedsymbol" error.
