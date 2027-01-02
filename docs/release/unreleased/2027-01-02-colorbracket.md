  - **Coloured cells and boxes keep their colour under pagecolor or bclogo**: they were black and printed `gray].8`, with an Error
    each. So they do where a paper redefines `\pagecolor`. In an adjustbox with a `bgcolor`, coloured text stays coloured text, not
    a coloured ground, and the colour of a `cframe` or `cfbox` is the frame's alone.
