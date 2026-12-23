## Closes

- TIMEBUDGET, its math half: math parsing stops in time to write the document (`Fatal:Timeout:TimeBudget`,
  OXIDIZED_DESIGN_DIVERGENCES #1326; 2202.05585, 2104.08222, 0810.4373, 2309.15933, 1604.05376 at a 100 s limit). Guards
  `stomach::time_budget::tests`, `core_interface::math_stop::tests::the_time_budget_*`,
  `113_streaming_core::the_time_budget_*`. A streamed run's pace leaves out the work between two segments, which stopped
  papers that end in time (1906.02170, 2308.09670, 2101.02031). XML output keeps no time for post-processing
  (`Config::post_follows`; 2204.05240, 2611.10069, 2609.34830, 2312.17275 at 60 s, 2503.14381 at 19 s). The rest is
  TIMEBUDGETIMG and TIMEBUDGETPACE.

## Rows

v0.8.1:

  - TIMEBUDGETIMG — [reliability] image conversion can still run into `--timeout` after math parsing: 360 of 365 s in
    2210.06397, 240 of 258 s in 2303.10982, 125 of 237 s in 1610.07922, 79 of 187 s in 2312.00429; 2101.07941 stopped its
    math with 78 s left, then ran out converting images. Stop taking jobs from the queue
    (`latexml_post/src/graphics.rs`) while the page can still be written (`watchdog::time_left`), with one Fatal that counts
    the images left; 3

v0.8.2:

  - TIMEBUDGETPACE — [reliability] the time budget reckons 80 to 135 µs per element whatever the host's pace: on a loaded
    host 2501.00690, 2512.15029, 2104.11857 (one run in three each) and 2008.09862 (two in three) stop math parsing and still
    run into the limit, as 2204.05240 and four more did as XML at a load of 138. The other way, 0810.4373 needs 27 µs per
    element: replayed on a host 1.3 times slower it stops at 30 % of its formulas, though it would end at 133 s. And the
    first formulas can project too much for the rest: 2603.12258 stops with 12 % read at limits of 107 and 118 s, though it
    ends in 90 s, and 2308.09670 in one run of three at 180 s (152 s). Under a
    28-fold comparison run 2209.15194 stopped at 51 s with 7,867 of 11,055 formulas left, though both builds end it in 103 s side
    by side; 2003.14184 was saved there and lost by both beside other work. Scale both figures by the pace of a phase already
    timed; 2
  - TIMEBUDGETXMLPOST — [reliability] XML output that is post-processed (`--post`, `--embed`, `--pmml`) keeps the time an HTML
    page needs: 2611.22008 at 60 s stops with 8,957 of 13,296 formulas unparsed, though it ends at 40 to 43 s. Keep the
    finalize share plus a measured figure where no stylesheet applies. And the counts of spilled formulas stay after a stop
    at the memory fuse (`core_interface.rs`, the cheap partial), so a `.bib` read next is budgeted as the whole paper (by
    reading, no paper); 2
