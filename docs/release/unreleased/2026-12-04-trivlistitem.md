  - **A `{trivlist}` keeps a document's own `\item`**, which was replaced by the list's item so its arguments printed as
    text; it now runs, and a copied `\olditem` or a call of `\@item` makes the list's items with their labels. Guards
    `perfect_kernel_batch61::{trivlist_keeps_a_documents_own_item, trivlist_kept_item_calls_at_item}`.
