## Notes

  - LSTINLINEEOLCOLLECTED: a line end is a space for `\lstinline` where TeX has read the body as an argument (amsmath,
    tabularx, tabulary, tabu, xltabular), and listings' Error where it reads the file (a paragraph, `tabular`,
    `equation`, `aligned`). `listings_sty.rs` `lst_body_is_collected`.
