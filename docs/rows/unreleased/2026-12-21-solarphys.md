## Closes

  - AUTHBIND, its solarphysics part (`latexml_contrib` `solarphysics_cls.rs`: the class and its addons read raw, the title
    block's setters the frontmatter's, kluwer_cls's `TITLE_BLOCK` and `vtex_authors.rs`, the keyed `\author`/`\address`
    bmcart shares. Guard repros `sectioning-frontmatter/solarphysics_keyed_authors_and_addresses`,
    `solarphysics_institutes_marked_and_unmarked`, `solarphysics_separators_after_emails`; witnesses
    2010.10167, 1603.04555, 1707.05971, 1210.6691, 1202.3601, 1203.1018)

## Rows

v0.8.2:

  - EMAILTRAILSEP — [frontmatter] LOW: an entry e-mail typed `\url{a@x},` is read as `,` and lost with no Warning when the
    group's e-mails and authors differ in number (`resolver/post.rs:2009`): kluwer with three authors marked 1 and
    `\institute{$^{1}$ Univ One, Oslo\\ email: \url{qq@x.org},\\ email: \url{ww@y.org}}`; llncs keeps both; 1
  - SOLAEMAILORDER — [frontmatter] LOW: 2202.13838's three e-mails on one author come out in another order than printed
    (jajj55, jj, jdotjavaraiah for jajj55, jdotjavaraiah, jj); 1
