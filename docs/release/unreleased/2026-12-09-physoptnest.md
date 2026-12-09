  - **physics' optional arguments pair nested brackets**, as LaTeX's own argument reader does: `\Tr[\fat[\ell]{h}]`,
    `\Pr[A[B]C]`, `\sin[a[b]](x)` and `\dv[\fat[2]{n}]{f}{x}` keep their whole argument; brackets that never pair
    before the paragraph ends give TeX's Error and keep their text.
