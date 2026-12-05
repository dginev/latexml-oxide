use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: pgfrcs.sty.ltxml
  InputDefinitions!("pgfutil-common", extension => Some(Cow::Borrowed("tex")));
  InputDefinitions!("pgfutil-latex",  extension => Some(Cow::Borrowed("def")));
  InputDefinitions!("pgfrcs.code",    extension => Some(Cow::Borrowed("tex")));
  // A paper's own pgf 2.x `pgfrcs.code.tex` reads `\Provides…RCS` only as `[…] $Header…$` (`\let\next=` scans to a
  // `$`), while TeX Live's pgf files call `\Provides…RCS{name}`: §395 at every such file (1301.4975). The binding
  // wins over the copy (FIDELITY_CHARTER §5): TL 2025's tolerant forms, pgfrcs.code.tex:54-131
  // without its comments, and its fallback version macros (:26-29) where the copy lacks them.
  RawTeX!(r"\ifx\pgfversiondate\undefined
  \def\pgfrevision{0.0}\def\pgfversiondate{2014-07-01}\def\pgfrevisiondate{2014-07-01}%
\fi
\ifx\pgfversion\undefined\def\pgfversion{0.0}\fi
\def\ProvidesFileRCS{%
    \let\pgfrcs@final=\ProvidesFileRCS@
	\pgfrcs@parseinput
}
\def\ProvidesFileRCS@#1{%
    \ProvidesFile{#1}[\pgfversiondate\space v\pgfversion\space(\pgfrevision)]%
}
\def\pgf@remove@ext#1.#2\relax{%
    \def\pgfretval{#1}%
}%
\def\ProvidesPackageRCS{%
	\let\pgfrcs@final=\ProvidesPackageRCS@
	\pgfrcs@parseinput
}
\def\ProvidesPackageRCS@#1{%
    \pgf@remove@ext#1.\relax
    \edef\pgfrcs@marshal{{\pgfretval}[\pgfversiondate\space v\pgfversion\space(\pgfrevision)]}%
    \expandafter\ProvidesPackage\pgfrcs@marshal
}
\def\ProvidesClassRCS{%
	\let\pgfrcs@final=\ProvidesClassRCS@
	\pgfrcs@parseinput
}
\def\ProvidesClassRCS@#1{%
    \pgf@remove@ext#1.\relax
    \edef\pgfrcs@marshal{{\pgfretval}[\pgfversiondate\space v\pgfversion\space(\pgfrevision)]}%
    \expandafter\ProvidesClass\pgfrcs@marshal
}
\def\pgfrcs@parseinput@bracket{[}%
\def\pgfrcs@parseinput@dollarsign{$}%
\def\pgfrcs@parseinput#1{%
	\def\pgfrcs@parseinput@{#1}%
	\ifx\pgfrcs@parseinput@\pgfrcs@parseinput@bracket%
		\let\next=\pgfrcs@parseinput@opt
	\else
		\ifx\pgfrcs@parseinput@\pgfrcs@parseinput@dollarsign
			\let\next\pgfrcs@parseinput@dollar
		\else
			\def\next{\pgfrcs@final{#1}}%
		\fi
	\fi
	\next
}
\def\pgfrcs@parseinput@opt#1] ${%
	\pgfrcs@parseinput@dollar
}%
\def\pgfrcs@parseinput@dollar#1${%
	\pgf@parseid $#1$%
	\edef\pgfrcs@parseinput@{\pgf@rcsfile.\pgf@rcssuffix}%
	\expandafter\pgfrcs@final\expandafter{\pgfrcs@parseinput@}%
}%
\def\pgf@parseid $#1: #2.#3,v #4 #5/#6/#7 #8${%
  \pgf@parsercsfile$#2/$
  \def\pgf@rcssuffix{#3}
  \def\pgf@rcsrevision{#4}
  \def\pgf@rcsdate{#5/#6/#7}
}
\def\pgf@parsercsfile$#1/#2${
  \def\pgf@temp{#2}
  \ifx\pgf@temp\pgfutil@empty
    \def\pgf@rcsfile{#1}
  \else
    \pgf@parsercsfile$#2$
  \fi}");

  // Pre-set \pgfsysdriver and re-route pgfutil's IfFileExists so
  // pgfsys.code.tex's `\pgfutil@InputIfFileExists{\pgfsysdriver}{}{...}`
  // resolves to our pgfsys-latexml.def binding. The pgf.sty binding does
  // this too, but `\usepackage{nicematrix}` (driver: 2402.09676) and
  // similar packages load pgfcore.sty DIRECTLY — bypassing pgf.sty —
  // so the assignment had never fired. pgfrcs is the earliest-loaded
  // pgf-stack binding, so pre-set here.
  DefMacro!("\\pgfsysdriver", "pgfsys-latexml.def");
  assign_value("pgfsys-latexml.def_binding_available", true, Some(Scope::Global));
  Let!("\\pgfutil@IfFileExists", "\\IfFileExists");
});
