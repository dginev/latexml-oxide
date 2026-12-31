% Beside class_package_leaves_a_name_undefined_CONTROL.tex: elsarticle, and a package by a command of the class's own.
\ProvidesClass{lxldfkeeps}
\LoadClass{elsarticle}
\newcommand\lx@load[1]{\RequirePackage{#1}}
\lx@load{lxldfleaves}
