## Closes

  - AMSTHMCOPYQED's rc2 error (no row of its own: a class copy's `{proof}` refused by the lock never ran its begin
    code, so asl.cls's `\oldqedsymbol` was undefined; guard
    `perfect_kernel_batchamsthmcopyqed::proof_copy_code_runs_for_its_effects`). Row AMSTHMCOPYQED (the class's own
    end marks ⊣/QED/□) stays open.
