  - **An environment's end also ends a list opened by its command form inside it**
    (`\begin{claim}\enumerate\item a\end{claim}`), as in LaTeX: no error, the environment's end hooks print in the
    list's last item, and the text after the environment follows it. Guard `guard_rows::boxes_groups`.
