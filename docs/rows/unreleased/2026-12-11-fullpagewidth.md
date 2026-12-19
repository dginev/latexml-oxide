## Rows

v0.8.2:

  - GEOMNOOPTS — [binding] geometry loaded without options after fullpage leaves pictures at 345pt where pdflatex
    gives geometry's default layout, 430.00462pt; the same on main; 1

## Closes

  - FULLPAGEWIDTH (2211.09760 Fig. 1, ar5iv issue 293; agent_reports/2026-12-11_rootcause_TIKZNOTEROWS.md A1):
    fullpage's text width (469.75502pt in an 11pt article) inside SVG pictures, through geometry's shared picture
    page; the last page assignment sets the page; guards `perfect_kernel_batchfullpagewidth`.
