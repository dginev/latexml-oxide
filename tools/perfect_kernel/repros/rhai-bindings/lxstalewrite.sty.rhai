// The binding for write_to_a_stale_closed_stream_goes_to_the_log.tex: stores at port 15 what a latex dump built before
// `\closeout` cleared its stream holds there (`V output_file:15 B 0`, from latex.ltx's `\immediate\closeout15`).
AssignValue("output_file:15", false, "global");
