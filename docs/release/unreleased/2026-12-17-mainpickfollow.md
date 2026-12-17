  - **A main file's input is found as pdflatex finds it**: when the main-file detection looks for the
    `\begin{document}` of a main file in the files it reads in, it resolves each name as pdflatex opens it, so
    `\input{body.sec}` (read as `body.sec.tex`), `\input{"my body"}`, `\input{my body}`, `\input{ body }`,
    `\InputIfFileExists{body}{}{}`, `\@input{body}` and `\input{{body}}` no longer lose the main file to a template
    beside it. Each file is read once however its path is spelled, and the files it reads in are followed from the
    shallowest depth it is met (a file first met four inputs deep has its inputs followed again when the main reads
    it in), so a source whose files `\subimport` each other through `d/../` folders no longer runs into the timeout;
    a name a file repeats is looked up once, and at most 256 distinct files and 65,536 names are read per candidate,
    with an Info line when a limit leaves a candidate undecided. Guards
    `main_tex::tests::{a_preamble_with_its_own_documentclass_is_not_the_main,
    the_follower_reads_each_file_once_and_at_most_its_cap,
    the_follower_looks_each_name_up_once_and_at_most_its_cap}`,
    `archive_tests::the_worker_picks_the_main_file_by_the_shared_chooser`,
    `perfect_kernel_batchmainpickfollow::{batchmainpickfollow_a_directory_input_logs_the_follower_cap,
    batchmainpickfollow_a_main_decided_past_the_name_cap_logs_no_info}`.
