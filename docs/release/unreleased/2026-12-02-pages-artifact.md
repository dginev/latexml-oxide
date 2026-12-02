  - **The rustdoc site deploys through GitHub Pages' artifact flow, so a clone no longer carries its history (issue
    1124).** Each deploy committed the rendered docs to a `gh-pages` branch and never deleted old files, so the branch
    held every past version of the site, including rustdoc's hash-named search-index shards and the docs of crates
    since renamed, and it made up most of a clone's size. `rustdoc.yml` now uploads `target/doc` as a Pages artifact
    and deploys it, so the site serves exactly the current docs; the `gh-pages` branch is retired.
