// The binding for cl9_unrecorded_affiliation.tex and cl9_two_unrecorded_calls_in_order.tex: a contact its constructor
// queues with Perl's deprecated `\@add@to@frontmatter`, which no API call records (as moderncv_cls.rs's constructors).
DefConstructor("\\lxunrecordedcontact{}", "^ <ltx:contact role='affiliation'>#1</ltx:contact>");
DefMacro("\\affiliation{}", "\\@add@to@frontmatter{ltx:creator}{\\lxunrecordedcontact{#1}}");
