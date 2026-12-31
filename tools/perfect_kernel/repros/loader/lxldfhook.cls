% Beside class_hook_reads_a_language_file.tex: a class that loads babel once its own file is read.
\ProvidesClass{lxldfhook}
\LoadClass{article}
\AddToHook{class/after}{\RequirePackage[frenchb,english]{babel}}
