# syntax=docker/dockerfile:1
#
# Unified Dockerfile for BOTH published latexml-oxide images — select with --target:
#
# GITSHA is REQUIRED: .git is out of context (.dockerignore), so it is the only way
# THIRD-PARTY-NOTICES section 7 can name the commit its relink pointer promises. The
# notices stage refuses to build without it rather than ship "commit: unknown".
#
#   # general-purpose CLI  →  ghcr.io/dginev/latexml-oxide  (DEFAULT target)
#   docker build --target cli --build-arg GITSHA=$(git rev-parse HEAD) -t ghcr.io/dginev/latexml-oxide .
#   docker run --rm -v "$PWD:/work" ghcr.io/dginev/latexml-oxide paper.tex
#
#   # CorTeX fleet worker  →  ghcr.io/dginev/latexml-oxide/cortex-worker
#   export HOSTTIME=$(date -Iminute)
#   docker build --target worker --build-arg HOSTTIME=$HOSTTIME \
#     --build-arg GITSHA=$(git rev-parse HEAD) -t cortex-worker .
#   docker run --network host -v /opt/cortex-scratch:/opt/cortex-scratch \
#     --hostname="$(hostname)" cortex-worker 127.0.0.1
#
# DRY consolidation of the former root Dockerfile + docker/cli.dockerfile +
# docker/cortex-worker.dockerfile: every dependency is declared ONCE in the
# shared `texbase` (runtime) + `toolchain` (build) stages; only the per-binary
# build command, runtime COPY, and entrypoint differ per target. Both binaries
# ride the same TeX Live + graphics environment, so a paper converts identically
# whether run through the CLI or the fleet worker.
#
# Fleet worker details: the Rust counterpart of the legacy Perl fleet image
# (LaTeXML-Plugin-CorTeX/Dockerfile) — same dispatcher, ZMQ ports (51695/51696),
# and result-archive contract; different engine + service name
# (`oxidized_tex_to_html`). Scratch (TMPDIR) is disk-backed at /opt/cortex-scratch:
# bind-mount a host dir on a SEPARATE physical disk from the OS. Do NOT stage on a
# ramdisk — /dev/shm exhaustion under a large fleet truncates inputs → empty
# results (CorTeX D-18). Give each container a unique --hostname.

# ===========================================================================
# texbase — the SINGLE place runtime dependencies live. Full arXiv-capable TeX
# Live + graphics tools + runtime C libs, shared by both images. The
# comprehensive TeX Live (lang-all / fonts-extra / pstricks / …) matters for the
# arXiv long tail: latexml-oxide reads the texmf tree via kpathsea at convert
# time, so a minimal `texlive-latex-base` would fail real papers' exotic
# `\usepackage`s and fonts. libzmq5 is used only by the worker (harmless, small,
# in the CLI image). Sharing ONE base guarantees the worker's baked dumps match
# the runtime TeX Live (TL2023) — a Perl-vs-Rust delta is then the engine, not
# the texmf tree.
# ===========================================================================
FROM ubuntu:24.04 AS texbase
ENV TZ=America/New_York DEBIAN_FRONTEND=noninteractive
RUN ln -snf /usr/share/zoneinfo/$TZ /etc/localtime && echo $TZ > /etc/timezone
RUN set -ex && apt-get update -qq && apt-get install -qy --no-install-recommends \
      texlive texlive-fonts-extra texlive-lang-all texlive-latex-extra \
      texlive-bibtex-extra texlive-science texlive-pictures texlive-pstricks \
      texlive-publishers \
      libxml2 libxslt1.1 libkpathsea6 libzmq5 \
      ghostscript imagemagick poppler-utils mupdf-tools dvipng dvisvgm \
      ca-certificates \
    && rm -rf /var/lib/apt/lists/*
# ghostscript is EXPLICIT (only a *Recommends* of imagemagick, so
# `--no-install-recommends` would drop it): `gs` is the EPS/PS rasterizer AND
# ImageMagick's PS/EPS/PDF delegate — without it every EPS/PS figure fails
# `imageprocessing:failed_to_convert` (PDFs survive via mutool/pdftocairo).
# poppler-utils → pdftocairo; mupdf-tools → `mutool draw` (first-choice PDF
# rasterizer, faster + more gzip-compressible on the canvas slow-tail).

# The image redistributes these (A)GPL tools unmodified: record, for each, the exact
# Ubuntu source package and where to get it (THIRD-PARTY-NOTICES §4). Both targets
# inherit it from this stage.
RUN set -e; d=/usr/local/share/doc/latexml-oxide; mkdir -p "$d"; \
    dpkg-query -W -f='${Package} ${Version} ${source:Package} ${source:Version}\n' \
      ghostscript mupdf-tools poppler-utils > /tmp/srcpkgs; \
    { echo "Source of the GPL/AGPL programs redistributed unmodified in this image,"; \
      echo "as Ubuntu built them (binary package, version; source package, version, URL):"; \
      echo; \
      while read -r pkg ver src srcver; do \
        echo "$pkg $ver; source $src $srcver: https://launchpad.net/ubuntu/+source/$src/$srcver"; \
      done < /tmp/srcpkgs; } > "$d/THIRD-PARTY-SOURCES"; \
    [ "$(wc -l < /tmp/srcpkgs)" -eq 3 ]; rm -f /tmp/srcpkgs; cat "$d/THIRD-PARTY-SOURCES"

# Let ImageMagick read/write PDF/EPS and raise its resource ceilings — arXiv
# figures need it (Debian's default policy.xml blocks PDF/EPS). Same patch the
# legacy Perl image applies; benefits both the CLI and the worker.
RUN set -e; P=/etc/ImageMagick-6/policy.xml; if [ -f "$P" ]; then \
      sed -i -E 's/rights="none" pattern="([XE]?PS[0-9]?|PDF)"/rights="read|write" pattern="\1"/g' "$P"; \
      sed -i -E 's/(name="width" value=)"[^"]*"/\1"256KP"/'  "$P"; \
      sed -i -E 's/(name="height" value=)"[^"]*"/\1"256KP"/' "$P"; \
      sed -i -E 's/(name="area" value=)"[^"]*"/\1"4GiB"/'    "$P"; \
      sed -i -E 's/(name="disk" value=)"[^"]*"/\1"6GiB"/'    "$P"; \
      sed -i -E 's/(name="memory" value=)"[^"]*"/\1"4GiB"/'  "$P"; \
      sed -i -E 's/(name="map" value=)"[^"]*"/\1"4GiB"/'     "$P"; \
    fi

# ===========================================================================
# toolchain — the SINGLE place build dependencies live. Build deps for BOTH
# binaries (union): mold (the linker pinned by .cargo/config.toml), the engine's
# libxml2/libxslt/kpathsea headers, plus the worker-only clang+libclang (a
# `cortex`-feature dep runs bindgen) and libzmq3-dev (pericortex → zmq). The
# worker-only deps are harmless for the CLI build and cost nothing in the final
# CLI image (build stages are discarded). rustup installs the stable Rust
# rust-toolchain.toml names on the first cargo invocation.
# ===========================================================================
FROM texbase AS toolchain
RUN set -ex && apt-get update -qq && apt-get install -qy --no-install-recommends \
      build-essential pkg-config mold git curl \
      libxml2-dev libxslt1-dev libkpathsea-dev \
      clang libclang-dev libzmq3-dev \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --default-toolchain none
# Optional pinned toolchain (the exact stable, e.g. `1.100.1`, from release.yml's
# `prepare` job). When set, overrides `rust-toolchain.toml` via
# `RUSTUP_TOOLCHAIN` and pre-installs once for all downstream build stages
# (`notices`, `build-worker`, `build-cli`). When unset (local `docker build`),
# rustup reads `rust-toolchain.toml` as before. On a dated nightly (a release
# built on `RELEASE_TOOLCHAIN`) the two image builds run rustc's frontend on one
# thread, for reproducible binaries (tools/release_frontend_flags.sh).
ARG RUST_TOOLCHAIN=""
ENV RUSTUP_TOOLCHAIN=${RUST_TOOLCHAIN}
RUN if [ -n "$RUST_TOOLCHAIN" ]; then \
      rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --no-self-update; \
    fi
WORKDIR /src

# ===========================================================================
# notices — the THIRD-PARTY-NOTICES both images ship.
# ===========================================================================
# These images are a DISTRIBUTION CHANNEL: docker.yml pushes them to GHCR on
# release-publish, so each one hands a user the binary with statically linked LGPL
# code in it (libkpathsea; libmarpa's libavl/obstack files) and, in the worker, the
# W3C/Mozilla SVG schemas whose license requires their notice travel with every
# copy. They shipped neither the notices nor even our own LICENSE until 0.7.4.
#
# The lesson F7 (the bare Windows .exe) and F9 (the .deb, assembled by cargo-deb)
# taught twice: an artifact built by a DIFFERENT tool does not inherit the staging
# done for the others. `tools/make_release.sh` never runs here, so this stage is
# where the container's notices have to come from.
#
# Generated ONCE for both targets: this stage shares `toolchain` + `COPY . .` with
# build-cli/build-worker, so the context layer is cached, and cargo-about is built
# once rather than in each build stage. The two images link DIFFERENT graphs
# (`runtime-bindings` vs `cortex` — the worker adds zmq/pericortex), so section 5
# is generated per-target rather than shared: one file each, attributing exactly
# what that image contains.
FROM toolchain AS notices
COPY . .
RUN cargo install cargo-about --locked --features cli
# .git is out of context (see .dockerignore), so gen_notices.sh cannot resolve our
# own commit for section 7's relink pointer; docker.yml passes the real sha here.
ARG GITSHA=unknown
ARG CARGO_LOCKED=0
ENV LATEXML_SELF_REV=${GITSHA}
ENV CARGO_LOCKED=${CARGO_LOCKED}
# Each image gets the notices for ITS OWN graph. cli takes gen_notices.sh's default
# (= build-cli's set); worker must override, since `--features cortex` pulls
# zmq/zeromq-src and no rhai. Change a stage's features → change its override here.
RUN set -ex \
 && tools/gen_notices.sh /tmp/THIRD-PARTY-NOTICES.cli \
 && NOTICES_CARGO_FEATURES="--no-default-features --features cortex" \
      tools/gen_notices.sh /tmp/THIRD-PARTY-NOTICES.worker
# Prove it rather than assume it -- the same readback make_release.sh does on the
# .deb. A truncated notice is invisible from outside: the image runs fine either way.
# This mirrors release.yml's gate and must stay in step with it: it was weaker on
# both counts that matter, and a gate that is quietly the weaker copy is how the
# thing it guards ships broken. The last three needles are sentences from the LGPL/GPL
# BODIES (each unique to one file), not the titles gen_notices.sh echoes -- title
# needles pass over three 0-byte license texts. The crate count catches a section 5
# that rendered nothing, which no line-count floor can (section 6 alone is 1341 lines).
RUN set -ex; for f in /tmp/THIRD-PARTY-NOTICES.cli /tmp/THIRD-PARTY-NOTICES.worker; do \
      for needle in "2.4 ar5iv-css" "3.2 libkpathsea" "3.3 libmarpa" "5. RUST DEPENDENCY LICENSES" \
                    "6. COPYLEFT LICENSE TEXTS" "7. SOURCE PROVENANCE" \
                    "This License Agreement applies to any software library or other" \
                    "0. Additional Definitions." "16. Limitation of Liability."; do \
        grep -qF "$needle" "$f" || { echo "$f is missing: $needle" >&2; exit 1; }; \
      done; \
      if sed -n '/^7\. SOURCE PROVENANCE/,$p' "$f" | grep -qE "unresolved|commit: unknown"; then \
        echo "$f section 7 has an unresolved source revision (pass --build-arg GITSHA=\$(git rev-parse HEAD))" >&2; exit 1; \
      fi; \
      c="$(sed -n '/^5\. RUST DEPENDENCY LICENSES/,/^6\. COPYLEFT LICENSE TEXTS/p' "$f" | grep -c '^Applies to:' || true)"; \
      [ "$c" -ge 50 ] || { echo "$f section 5 attributes only $c crates" >&2; exit 1; }; \
    done

# ===========================================================================
# CorTeX fleet worker (--target worker)
# ===========================================================================
# build-worker: cortex_worker carries `required-features = ["cortex"]`, so the
# feature set is MANDATORY. `--no-default-features` drops `runtime-bindings`: the
# worker uses compiled-in bindings only. Profile
# `maxperf-cortex` = maxperf's real levers (opt-level=3, fat LTO, CGU=1) but with
# `panic = "unwind"` restored — MANDATORY, because the worker relies on
# `catch_unwind` to isolate per-paper panics (maxperf's abort would crash the
# whole fleet child on one bad paper). Also build latexml_oxide: its `--init`
# generates the kernel dumps baked into the runtime stage (cortex_worker has no
# --init of its own); it rides the same profile / target dir / dep graph.
FROM toolchain AS build-worker
COPY . .
# Deterministic telemetry/version provenance: the build context excludes `.git`
# (see `.dockerignore`), so build.rs can't derive the sha itself — stamp both
# `LATEXML_GIT_SHA_OVERRIDE` (latexml_core telemetry) and `LATEXML_GIT_SHA`
# (latexml_oxide --version / banner). `unknown` is the honest default for a
# bare `docker build`; CI passes the real short sha.
ARG GITSHA=unknown
ARG CARGO_LOCKED=0
ENV LATEXML_GIT_SHA_OVERRIDE=${GITSHA}
ENV LATEXML_GIT_SHA=${GITSHA}
RUN set -ex \
 && locked="" \
 && if [ "$CARGO_LOCKED" = "1" ]; then test -s Cargo.lock; locked="--locked"; fi \
 && . tools/release_frontend_flags.sh \
 && cargo build $locked --profile maxperf-cortex --no-default-features --features cortex \
      --bin cortex_worker --bin latexml_oxide

FROM texbase AS worker
ARG HOSTTIME
ENV DOCKER_BUILD_TIME=$HOSTTIME
# The worker binary, plus latexml_oxide (only to generate dumps).
# maxperf-cortex outputs live in target/maxperf-cortex/.
COPY --from=build-worker /src/target/maxperf-cortex/cortex_worker /usr/local/bin/
COPY --from=build-worker /src/target/maxperf-cortex/latexml_oxide /usr/local/bin/
# What's left at the workspace root: DTD/, Profiles/, LaTeXML.catalog — plus the
# resources/dumps/ mountpoint the --init below writes into. The conversion
# resources proper are NOT here and are not read from disk: XSLT/CSS/javascript
# live in latexml_post/resources/ and RelaxNG in latexml_core/resources/, each
# `include_str!`d into the binary (crates.io packaging, docs/release/
# CRATES_IO_PUBLISH.md B3a/B3b). The binary is self-contained by design.
COPY --from=build-worker /src/resources/ /usr/local/share/latexml-oxide/resources/
# Redistributing the binary (which embeds, among others, the W3C/Mozilla SVG
# schemas) obliges us to carry their terms with it. Generated for THIS image's
# feature set.
COPY --from=build-worker /src/LICENSE /usr/local/share/doc/latexml-oxide/LICENSE
COPY --from=notices /tmp/THIRD-PARTY-NOTICES.worker \
     /usr/local/share/doc/latexml-oxide/THIRD-PARTY-NOTICES
# Bake the ambient-year TeX kernel dumps into the image (the Rust analog of the
# Perl image's `make formats`). `.gitignore`/`.dockerignore` ship no dumps, so
# without this every one-conversion child re-bootstraps the kernel (~2 s/paper).
# `latexml_oxide --init` writes plain/latex.<year>.dump.txt under CWD/resources/
# dumps; the worker reads them via LATEXML_DUMP_DIR (disk, not embedded — fine
# inside a fixed image).
ENV LATEXML_DUMP_DIR=/usr/local/share/latexml-oxide/resources/dumps
RUN cd /usr/local/share/latexml-oxide && mkdir -p resources/dumps \
    && latexml_oxide --init=plain.tex \
    && latexml_oxide --init=latex.ltx \
    && ls -la resources/dumps/*.dump.txt
COPY docker/cortex-worker-entrypoint.sh /usr/local/bin/cortex-worker-entrypoint.sh
RUN chmod +x /usr/local/bin/cortex-worker-entrypoint.sh
# Disk-backed scratch — bind-mount a host dir here at run (see header).
RUN mkdir -p /opt/cortex-scratch
ENV TMPDIR=/opt/cortex-scratch
ENTRYPOINT ["cortex-worker-entrypoint.sh"]

# ===========================================================================
# General-purpose CLI (--target cli) — DEFAULT target (last stage)
# ===========================================================================
# build-cli: the distribution recipe (`runtime-bindings`, maxperf) — the same feature set as the GitHub-release binaries.
#
# `runtime-bindings` is ON for END-USER CONVENIENCE: drop a `<pkg>.sty.rhai` beside
# a document to add or override a binding, no toolchain, no rebuild.
#
# NOT a deployment recipe: the same mechanism executes a `.rhai` found beside an
# *untrusted* source, so deployments converting trees they did not author should drop
# `--features runtime-bindings` (docs/release/SAFETY.md §H). The `worker` stage above
# — our arXiv fleet — accordingly builds `--features cortex` without it.
#
# make_formats runs FIRST — it builds a debug latexml_oxide and emits
# the two --init dumps (plain.tex + latex.ltx) into resources/dumps/; the maxperf
# build that follows EMBEDS them (latexml_engine/build.rs scans resources/dumps/),
# as in every release binary. An embedded format serves only a machine whose TeX
# tree cannot supply it, so in this image, which has one, the `cli` stage's own do.
FROM toolchain AS build-cli
COPY . .
# Deterministic provenance (see build-worker) — `.git` is out of context.
ARG GITSHA=unknown
ARG CARGO_LOCKED=0
ENV LATEXML_GIT_SHA_OVERRIDE=${GITSHA}
ENV LATEXML_GIT_SHA=${GITSHA}
ENV CARGO_LOCKED=${CARGO_LOCKED}
RUN set -ex \
 && locked="" \
 && if [ "$CARGO_LOCKED" = "1" ]; then test -s Cargo.lock; locked="--locked"; fi \
 && tools/make_formats.sh \
 && . tools/release_frontend_flags.sh \
 && cargo build $locked --no-default-features --features runtime-bindings \
      --profile maxperf --bin latexml_oxide \
 && strip --strip-all target/maxperf/latexml_oxide \
 && cp target/maxperf/latexml_oxide /usr/local/bin/latexml_oxide
# Where docker.yml placed the bundled ar5iv.css (resources/ar5iv-css/, tools/ar5iv-css.pin), the binary must write
# it from its embedded copy (its banner line, then the placed file's exact bytes) and link it alone under
# --nodefaultresources.
RUN set -ex \
 && if [ -f resources/ar5iv-css/ar5iv.min.css ]; then \
      mkdir -p /tmp/a5/out \
      && printf '\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n' > /tmp/a5/a5.tex \
      && (cd /tmp/a5 && latexml_oxide --css=ar5iv.css --nodefaultresources --dest=out/main.html a5.tex) \
      && grep -q 'href="ar5iv.css"' /tmp/a5/out/main.html \
      && head -n 1 /tmp/a5/out/ar5iv.css | grep -q '^/\*! ar5iv-css ' \
      && tail -n +2 /tmp/a5/out/ar5iv.css | cmp - resources/ar5iv-css/ar5iv.min.css \
      && rm -rf /tmp/a5; \
    fi

FROM texbase AS cli
COPY --from=build-cli /usr/local/bin/latexml_oxide /usr/local/bin/latexml_oxide
# This image redistributes the binary, so it carries the binary's terms: our CC0
# LICENSE plus the third-party notices (incl. the section 6 copyleft texts the
# statically linked LGPL code obliges and the section 7 relink pointer).
COPY --from=build-cli /src/LICENSE /usr/local/share/doc/latexml-oxide/LICENSE
COPY --from=notices /tmp/THIRD-PARTY-NOTICES.cli \
     /usr/local/share/doc/latexml-oxide/THIRD-PARTY-NOTICES
# The formats of this image's TeX Live, built once here as in `worker`: a container starts with an empty cache, so
# every `docker run` would otherwise build them (about 10 s).
ENV LATEXML_DUMP_DIR=/usr/local/share/latexml-oxide/resources/dumps
RUN mkdir -p "$LATEXML_DUMP_DIR" && cd /usr/local/share/latexml-oxide \
 && latexml_oxide --init=plain.tex \
 && latexml_oxide --init=latex.ltx \
 && ls -la resources/dumps/*.dump.txt
# Build-time self-test: the binary converts with its embedded XSLT/CSS/schema and article.cls from the image's TeX
# Live, loads both formats from LATEXML_DUMP_DIR and builds none (`[format_dumps]`). Fails the build otherwise.
RUN set -ex \
 && printf '\\documentclass{article}\n\\begin{document}\nHello from the latexml-oxide container.\n\\end{document}\n' > /tmp/hello.tex \
 && { latexml_oxide --dest=/tmp/hello.html /tmp/hello.tex 2> /tmp/hello.err || { cat /tmp/hello.err; exit 1; }; } \
 && cat /tmp/hello.err \
 && grep -q 'Hello from the latexml-oxide container' /tmp/hello.html \
 && [ "$(grep -cF "entries from $LATEXML_DUMP_DIR/" /tmp/hello.err)" -eq 2 ] \
 && { grep -F '[format_dumps]' /tmp/hello.err; [ "$?" -eq 1 ]; } \
 && rm -f /tmp/hello.tex /tmp/hello.html /tmp/hello.err
# Bind-mount your document tree here: `-v "$PWD:/work"`.
WORKDIR /work
ENTRYPOINT ["latexml_oxide"]
