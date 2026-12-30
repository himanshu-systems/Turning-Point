# Two images from one build: `--target guest` is the machine an agent works in, `--target service` is the program that
# Virtax's init runs in every such machine to tell it of captures and forks.

FROM rust:1.100-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS build
RUN rustup target add x86_64-unknown-linux-musl
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
# Static, because Virtax runs the service with the machine's own root around it, whatever that has or lacks.
RUN cargo build --release --locked -p tp-guest --target x86_64-unknown-linux-musl \
    && cp "$(find target/x86_64-unknown-linux-musl/release -maxdepth 1 -name tp-guest)" /tp-guest

# Only what compiling one file with rustc takes: no cargo, no C compiler, no second target.
FROM build AS toolchain
RUN set -e; from=$(rustc --print sysroot); to=/opt/rust; \
    mkdir -p $to/bin $to/lib/rustlib/x86_64-unknown-linux-gnu; \
    cp "$from/bin/rustc" $to/bin/; \
    cp "$from"/lib/*.so* $to/lib/; \
    cp -r "$from/lib/rustlib/x86_64-unknown-linux-gnu/bin" $to/lib/rustlib/x86_64-unknown-linux-gnu/; \
    cp -r "$from/lib/rustlib/x86_64-unknown-linux-musl" $to/lib/rustlib/

FROM scratch AS service
COPY --from=build /tp-guest /tp-guest
ENTRYPOINT ["/tp-guest", "service"]

FROM ubuntu:24.04@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09 AS guest
RUN apt-get update -qq \
    && apt-get install -y -qq --no-install-recommends redis-server >/dev/null \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd -g 990 tp-redis && useradd -u 990 -g 990 -M -s /usr/sbin/nologin tp-redis \
    && groupadd -g 991 tp-agent && useradd -u 991 -g 991 -M -s /usr/sbin/nologin tp-agent
COPY --from=toolchain /opt/rust /opt/rust
COPY guest/rustc /usr/local/bin/tp-rustc
COPY --from=build /tp-guest /usr/local/bin/tp-guest
COPY guest/workspace /srv/transformer
COPY guest/public_cases.json /opt/tp/public_cases.json
ENV TP_RUSTC=/usr/local/bin/tp-rustc
CMD ["/usr/local/bin/tp-guest", "boot"]
