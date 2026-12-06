  - **cleveref's counter prefix is computed natively (perf).** `\cref@constructprefix`, which every `\refstepcounter`
    runs under cleveref, answers without its TeX loop where cleveref's macros are 0.21.4's own (a paper's edited copy runs its macros) (OD #1243): 8 % fewer instructions on a
    cleveref paper, 42 % on 2,000 nested counter steps, output identical. Guard `perfect_kernel_batchcrefprefix`.
