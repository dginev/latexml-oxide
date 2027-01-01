  - **`\lstinline` over a line end in an `align` keeps its code**: no false Error (a regression) where amsmath, tabularx
    and their like read the body first, and the line end is a space there and in any argument.
