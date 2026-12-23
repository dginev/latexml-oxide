  - **Formulas with many plain `|` bars take less time**: the trees tried for one depth of nested bars are not built again for
    the deeper ones, and once 200 trees fail, the shared forest is read before more are tried. The readings are unchanged.
