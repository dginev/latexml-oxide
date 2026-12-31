% Beside class_reads_a_language_file_through_another.tex: a class that loads babel in a branch of its own.
\ProvidesClass{lxldfnaustrian}
\LoadClass{article}
\RequirePackage{ifthen}
\newboolean{lx@german}\setboolean{lx@german}{true}
\ifthenelse{\boolean{lx@german}}{\RequirePackage[english,naustrian]{babel}}{}
