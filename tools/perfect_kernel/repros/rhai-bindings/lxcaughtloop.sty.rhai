// Macros whose script catches the Fatal of an expansion loop (the repros caught_loop_fatal_in_a_script_stops_reading.tex
// and caught_loop_fatal_caught_again_in_a_script_stops_reading.tex): once, and again where a group it digests reads on.
DefMacro("\\lxcaught", || { try { Expand(T_CS("\\loopy")); } catch (e) { } "A" });
DefPrimitive("\\lxcaughttwice", || {
  try { Expand(T_CS("\\loopy")); } catch (e) { }
  try { Digest("{B}"); } catch (e) { }
});
