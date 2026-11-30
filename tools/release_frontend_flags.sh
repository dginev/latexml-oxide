# Sourced (`. tools/release_frontend_flags.sh`) right before a release build's `cargo build`: by tools/make_release.sh
# (every release.yml leg) and the Dockerfile's two image builds. On a nightly rustc (a release built on
# `RELEASE_TOOLCHAIN`, or reusing an RC that was) it runs rustc's frontend on one thread, `-Zunstable-options
# --jobs-frontend=1`: nightly defaults to two frontend threads since nightly-2026-11-14, and a parallel frontend is
# not guaranteed to give bit-identical output (rust-lang/rust#113349). Stable's frontend is single-threaded: no change.
#
# `RUSTFLAGS` replaces every config rustflags, so a leg that sets it (the jammy and Windows legs) gets the flags
# appended there; otherwise they go to `CARGO_TARGET_<HOST>_RUSTFLAGS`, which cargo joins with
# `.cargo/config.toml`'s target rustflags. POSIX sh: the Dockerfile's RUN lines run it under dash.
if rustc -vV | grep -q '^release: .*-nightly'; then
  if [ -n "${RUSTFLAGS:-}" ]; then
    RUSTFLAGS="$RUSTFLAGS -Zunstable-options --jobs-frontend=1"
    export RUSTFLAGS
  else
    release_frontend_var="CARGO_TARGET_$(rustc -vV | sed -n 's/^host: //p' | tr 'a-z.-' 'A-Z__')_RUSTFLAGS"
    eval "release_frontend_old=\${${release_frontend_var}:-}"
    export "${release_frontend_var}=${release_frontend_old:+${release_frontend_old} }-Zunstable-options --jobs-frontend=1"
    unset release_frontend_var release_frontend_old
  fi
  echo "release_frontend_flags: nightly rustc, its frontend on one thread (--jobs-frontend=1)" >&2
fi
