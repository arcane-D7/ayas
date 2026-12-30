FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config ca-certificates curl xvfb x11-utils xdotool x11-apps python3 \
    mesa-vulkan-drivers libvulkan1 vulkan-tools libegl1 libgles2 libgl1-mesa-dri \
    libx11-dev libxcursor-dev libxi-dev libxrandr-dev libxkbcommon-dev libxkbcommon-x11-dev \
    libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libwayland-dev wayland-protocols libfontconfig1-dev libfreetype-dev fonts-dejavu-core \
    libdbus-1-dev at-spi2-core dbus libasound2-dev \
 && rm -rf /var/lib/apt/lists/*
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.99.0
ENV PATH=/root/.cargo/bin:$PATH
COPY probe /work/m4/probe
RUN mkdir -p /work/m4-target
ENV CARGO_TARGET_DIR=/work/m4-target
