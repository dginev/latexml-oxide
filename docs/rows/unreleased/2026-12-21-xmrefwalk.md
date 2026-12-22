## Closes

- PERF2106 (2106.10165, 10,445 formulae, 91 % of its math parsing spent in 854 walks of the whole document: an `XMRef`
  the math parser's id snapshot misses is found through the document's id index, `latexml_core/src/document/id_index.rs`;
  guards `perfect_kernel_batchxmrefwalk`, `latexml_math_parser` `data::tests`)
