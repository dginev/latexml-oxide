  - **A class that inlines amsthm keeps its own proof end mark.** asl's ⊣ and nyjm's and univzil's □ end its proofs
    and its math `\qed`, as in the PDF, instead of ∎; a mark taking parameters or holding a `\par` stays ∎. Guards
    `perfect_kernel_batchamsthmmarks::*`, `perfect_kernel_batchamsthmmarkup::copy_qedsymbol_is_the_copys`.
