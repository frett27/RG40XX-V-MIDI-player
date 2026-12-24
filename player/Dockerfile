# Build image used by `cross` for the console (Allwinner H700, 64-bit ARM).
FROM ghcr.io/cross-rs/aarch64-unknown-linux-gnu:0.2.5

# libasound2: MIDI and audio. libgbm: display buffers for the GPU.
# libfontconfig: needed by the interface library, although our font is built in.
RUN dpkg --add-architecture arm64 \
    && apt-get update \
    && apt-get install --assume-yes --no-install-recommends \
        libasound2-dev:arm64 \
        libfontconfig1-dev:arm64 \
        libgbm-dev:arm64 \
    && rm -rf /var/lib/apt/lists/*

ENV PKG_CONFIG_ALLOW_CROSS=1 \
    PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig
