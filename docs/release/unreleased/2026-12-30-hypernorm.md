  - **A class that patches hyperref's `\hyper@normalise` converts again**: the macro takes no parameters and hands over
    to `\hyper@n@rmalise`, as in hyperref.sty, so `\preto`/`\appto` or a class's own copy work (IOS Press `iosart2x.cls`).
