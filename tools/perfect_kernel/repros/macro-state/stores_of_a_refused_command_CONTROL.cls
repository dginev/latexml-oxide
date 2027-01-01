\ProvidesClass{stores_of_a_refused_command_CONTROL}
\LoadClass{article}
\def\maketitle{\st@section\global\let\st@section\relax\global\let\st@cite\relax\global\let\st@bib\@empty}
\def\title#1{\gdef\st@title{#1}}
\def\author#1{\gdef\st@author{#1}}
\def\section#1{\gdef\st@section{#1}}
\def\cite#1{\gdef\st@cite{#1}}
\def\label#1{\let\st@label\relax\gdef\st@label{#1}}
\def\bibliography#1{\gdef\st@bib{#1}}
\def\st@read#1{\@ifundefined{st@#1}{\ClassError{stores}{no #1}{}}{#1 set}}
\def\stores{\st@read{title}, \st@read{author}, \st@read{section}, \st@read{cite}, \st@read{label}, \st@read{bib}.}
