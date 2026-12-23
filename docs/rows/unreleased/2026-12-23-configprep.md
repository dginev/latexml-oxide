## Closes

- CONFIGPREP: `latexml_oxide/src/config.rs` ports `Config.pm` `_prepare_options`; the command line, cortex_worker, the
  server and `api.rs` state their options as `UserOptions`, and post-processing and its render workers take one
  `PostPlan`. Output unchanged. Guards `config::tests::{prepare_follows_perls_rules, prepare_refuses_what_perl_refuses,
  a_post_plan_survives_json_unchanged}`.
