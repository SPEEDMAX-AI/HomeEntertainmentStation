# Feature-development container for the hub and the GPUI shell.
#
# It runs the shell on a virtual X display, so feature work does not need the Arch VM.
# What it cannot verify (session start, PAM lock, suspend, real gamepad, Steam, AVD)
# stays on the VM and belongs to acceptance.
# Owner: environment line (apps/hub/deploy/**). See README.md next to this file.
#
# Built and verified on Windows with Docker Desktop 29.10.2 (Linux containers) on
# 2027-01-02: the image builds, `cargo build` succeeds in both apps/hub and apps/shell,
# and hes-shell draws its first frame on Xvfb. Rendering uses the host GPU when the
# container is started with `/dev/dxg` + `/usr/lib/wsl` (Vulkan over D3D12, mesa dzn),
# and falls back to the software rasteriser when it is not. This list stays the single
# source of truth for what the container provides - when a new dependency appears, add
# it here rather than installing it inside a running container.
FROM archlinux:latest

ENV LANG=C.UTF-8

# Toolchain, the system libraries gpui/wgpu, cpal and gilrs link against, and the
# virtual display stack (Xvfb + x11vnc + noVNC). `libxkbcommon-x11` is what
# gpui_platform's x11 backend links; `noto-fonts-cjk` keeps Chinese UI text from
# rendering as tofu boxes (the first build reached the link step without either).
# `mpv` + `ffmpeg`: the player the hub spawns (and what QA's fixture scripts clip
# with), so mpv_args, the session lifecycle and `cfg(unix)` tests can run here - see
# README for what that is and is not evidence of (dzn Vulkan + null ALSA).
# `xdotool`: drives the shell's keys and window state from the container re-measure
# (windowminimize / key injection); the VM has it for the same reason.
RUN pacman -Sy --noconfirm archlinux-keyring \
 && pacman -Syu --noconfirm --needed \
      base-devel git curl rust pkgconf clang llvm python python-pip \
      mesa vulkan-icd-loader vulkan-headers \
      vulkan-dzn vulkan-tools \
      libxkbcommon libxkbcommon-x11 wayland wayland-protocols libxcb \
      fontconfig freetype2 noto-fonts noto-fonts-cjk \
      alsa-lib systemd-libs \
      mpv ffmpeg \
      xdotool \
      xorg-server-xvfb x11vnc \
 && pacman -Scc --noconfirm

# noVNC and websockify are AUR-only on Arch: take noVNC as a pinned tarball and
# websockify from PyPI, so the browser view does not depend on building an AUR helper.
RUN pip install --break-system-packages --no-cache-dir websockify==0.12.0 \
 && curl -fsSL https://github.com/novnc/noVNC/archive/refs/tags/v1.5.0.tar.gz \
      | tar -xz -C /opt \
 && mv /opt/noVNC-1.5.0 /opt/novnc

# There is no sound card in a container; a null ALSA device keeps cpal's stream open.
RUN printf 'pcm.!default { type null }\nctl.!default { type null }\n' > /etc/asound.conf

COPY entry.sh services.sh /usr/local/bin/
RUN chmod +x /usr/local/bin/entry.sh /usr/local/bin/services.sh \
 && git config --system --add safe.directory /work

ENV HES_DISPLAY=:99
WORKDIR /work
EXPOSE 6080

CMD ["/usr/local/bin/entry.sh"]
