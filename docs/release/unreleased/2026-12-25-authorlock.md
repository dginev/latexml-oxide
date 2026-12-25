  - **An author's own `\align`, `\equation`, `\text`, `\tag` or `\bibliography` is used.** A command that shares its name with a math
    environment or a list (`\def\align{\mathbf A}`, `\def\description{…}`) no longer stops the conversion, and `\begin{align}` stays the environment.
    `\let\equation\gather`, or an `{equation}` made of another display, is followed.
