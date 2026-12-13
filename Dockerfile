# nudod: the nudo server, as a static binary in an otherwise empty image.
#
#   docker build -t nudod --build-arg NUDO_COMMIT=$(git rev-parse --short HEAD) .
#   docker run -d -p 127.0.0.1:7878:7878 -e NUDO_TOKEN=$(openssl rand -hex 24) -v nudo-data:/data nudod

# Compiler used for the image. Pinned for reproducible builds; must be >= the
# workspace `rust-version` (MSRV) in Cargo.toml. Bump it on purpose, not by drift.
ARG RUST_VERSION=1.99
FROM rust:${RUST_VERSION}-alpine AS build
# musl-dev lets the bundled SQLite compile; musl targets link statically.
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY . .
# The image builds with the pinned compiler above, not the repo's floating
# `stable`; the repo's file would make rustup fetch another toolchain.
RUN rm -f rust-toolchain.toml
# .git stays out of the image, so the commit for the version comes from the build.
ARG NUDO_COMMIT=
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p nudod \
 && cp target/release/nudod /usr/local/bin/nudod
# The final image has no shell, so its folders are prepared here. SQLite needs a
# writable /tmp for VACUUM INTO. /data and /backups are world-writable with the sticky
# bit, like /tmp, so any NUDO_USER can use a fresh volume.
RUN mkdir -p /rootfs/data /rootfs/backups /rootfs/tmp \
 && chown 10001:10001 /rootfs/data /rootfs/backups \
 && chmod 1777 /rootfs/data /rootfs/backups /rootfs/tmp

FROM scratch
LABEL org.opencontainers.image.licenses="AGPL-3.0-or-later"
COPY --from=build /rootfs /
COPY --from=build /usr/local/bin/nudod /nudod
COPY --from=build /src/LICENSE /LICENSE

USER 10001:10001
ENV HOME=/data \
    NUDO_DB=/data/nudo.db \
    NUDO_LISTEN=0.0.0.0:7878 \
    NUDO_BACKUP_DIR=/backups
VOLUME ["/data", "/backups"]
EXPOSE 7878
# The image has no shell or curl: nudod checks itself.
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/nudod", "--health-check"]
# nudod stops gracefully on SIGTERM and takes a last backup of unsaved changes.
STOPSIGNAL SIGTERM
ENTRYPOINT ["/nudod"]
