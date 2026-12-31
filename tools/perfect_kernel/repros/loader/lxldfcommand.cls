% Beside class_loads_packages_by_its_own_command.tex: the packages' names are the arguments of a command of the class.
\ProvidesClass{lxldfcommand}
\LoadClass{article}
\newcommand\lx@load[1]{\RequirePackage{#1}}
\lx@load{xspace}\lx@load{cancel}\lx@load{amssymb}
