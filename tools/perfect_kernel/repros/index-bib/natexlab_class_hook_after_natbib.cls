\NeedsTeXFormat{LaTeX2e}\ProvidesClass{natexlab_class_hook_after_natbib}
\LoadClass{article}
\RequirePackage[numbers]{natbib}
\AtBeginDocument{\renewcommand\natexlab[1]{(#1)}}
