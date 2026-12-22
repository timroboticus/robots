#!/usr/bin/env bash
# Installs what a computer needs besides the devcontainer itself: git, Docker (or Podman) and the
# devcontainer CLI, and for the gpu variant the NVIDIA Container Toolkit. Skips what is there, asks
# before each sudo step, never removes anything.
#
#   scripts/install-host.sh [--dry-run] [--yes] [--native]
#
#   --dry-run  only say what it would do
#   --yes      don't ask
#   --native   also the tools to build on the host without a container: rustup, uv, go-task, sccache, mold
set -euo pipefail

dry=0 yes=0 native=0
for arg in "$@"; do
  case $arg in
    --dry-run) dry=1 ;;
    --yes | -y) yes=1 ;;
    --native) native=1 ;;
    *)
      sed -n '6,10s/^# \{0,1\}//p' "$0" >&2
      exit 1
      ;;
  esac
done

have() { command -v "$1" >/dev/null 2>&1; }
found() { echo "ok       $1"; }
todo() { echo "missing  $1"; }

run() {
  echo "+ $*"
  [ $dry = 1 ] && return
  "$@"
}

# Runs a command as root, after asking.
root() {
  local sudo=()
  [ "$(id -u)" = 0 ] || sudo=(sudo)
  if [ $dry = 0 ] && [ $yes = 0 ]; then
    read -r -p "Run as root: $* ? [y/N] " answer </dev/tty
    case $answer in y | Y | yes) ;; *) echo "Skipped." && return ;; esac
  fi
  run "${sudo[@]}" "$@"
}

if [ "$(uname -s)" = Darwin ]; then
  system=brew
elif [ -r /etc/os-release ]; then
  . /etc/os-release
  case " ${ID:-} ${ID_LIKE:-} " in
    *" fedora "* | *" rhel "* | *" centos "*) system=dnf ;;
    *" debian "* | *" ubuntu "*) system=apt ;;
    *" arch "*) system=pacman ;;
    *) system=unknown ;;
  esac
else
  system=unknown
fi
echo "System: $system"

apt_updated=0
package() {
  case $system in
    dnf) root dnf install -y "$@" ;;
    apt)
      [ $apt_updated = 1 ] || root apt-get update
      apt_updated=1
      root env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "$@"
      ;;
    pacman) root pacman -S --needed --noconfirm "$@" ;;
    brew) run brew install "$@" ;;
  esac
}

if [ $system = unknown ]; then
  cat <<'EOF'
This system is not one the script knows (Fedora/RHEL, Debian/Ubuntu, Arch, macOS). Install by hand:
  - git
  - Docker (https://docs.docker.com/engine/install/) or Podman
  - the devcontainer CLI (https://github.com/devcontainers/cli), or VS Code with the Dev Containers extension
  - for the gpu variant: the NVIDIA driver and the NVIDIA Container Toolkit
EOF
  exit 1
fi

# The base tools that the steps below use.
for tool in git curl; do
  if have $tool; then found "$tool"; else todo "$tool" && package $tool; fi
done
if [ $system != brew ] && ! have tar; then todo tar && package tar; fi
if ! have xz; then
  todo xz
  if [ $system = apt ]; then package xz-utils; else package xz; fi
fi
if [ $system = apt ] && [ ! -e /etc/ssl/certs/ca-certificates.crt ]; then todo ca-certificates && package ca-certificates; fi

if have docker; then
  found "docker ($(command -v docker))"
elif have podman; then
  found "podman ($(command -v podman)), used instead of Docker"
else
  todo "docker"
  case $system in
    dnf) package moby-engine ;;
    apt) package docker.io ;;
    pacman) package docker ;;
    brew)
      echo "On macOS, install Docker Desktop, Rancher Desktop or Podman Desktop and start it."
      ;;
  esac
  if [ $system != brew ] && have systemctl && [ -d /run/systemd/system ]; then
    root systemctl enable --now docker
    if ! id -nG | grep -qw docker; then
      root usermod -aG docker "$(id -un)"
      echo "Log out and in again, so that you can use docker without sudo."
    fi
  fi
fi

if have devcontainer; then
  found "devcontainer CLI ($(command -v devcontainer))"
else
  todo "devcontainer CLI"
  # The standalone install brings its own Node, so it needs nothing else.
  if [ $dry = 1 ]; then
    echo "+ curl -fsSL https://raw.githubusercontent.com/devcontainers/cli/main/scripts/install.sh | sh"
  elif curl -fsSL https://raw.githubusercontent.com/devcontainers/cli/main/scripts/install.sh | sh; then
    :
  elif have npm; then
    run npm install -g @devcontainers/cli
  else
    echo "Could not install it. See https://github.com/devcontainers/cli" >&2
  fi
fi

if [ $system != brew ] && { have nvidia-smi || [ -e /proc/driver/nvidia/version ] || lspci 2>/dev/null | grep -qi nvidia; }; then
  if have nvidia-smi && nvidia-smi >/dev/null 2>&1; then
    found "NVIDIA driver ($(nvidia-smi --query-gpu=name,driver_version --format=csv,noheader | head -1))"
  else
    echo "An NVIDIA card is there but its driver doesn't answer: install the driver for the gpu variant."
  fi
  if [ "$(command -v docker)" = "$HOME/.rd/bin/docker" ]; then
    echo "Rancher Desktop runs containers in a virtual machine that can't reach the card: use the cpu variant there."
  elif have nvidia-ctk; then
    found "NVIDIA Container Toolkit"
  else
    todo "NVIDIA Container Toolkit (for the gpu variant)"
    case $system in
      dnf)
        root curl -fsSL -o /etc/yum.repos.d/nvidia-container-toolkit.repo \
          https://nvidia.github.io/libnvidia-container/stable/rpm/nvidia-container-toolkit.repo
        package nvidia-container-toolkit
        ;;
      apt)
        root sh -c 'curl -fsSL https://nvidia.github.io/libnvidia-container/gpgkey | gpg --dearmor -o /usr/share/keyrings/nvidia-container-toolkit-keyring.gpg'
        root sh -c 'curl -fsSL https://nvidia.github.io/libnvidia-container/stable/deb/nvidia-container-toolkit.list | sed "s#deb https://#deb [signed-by=/usr/share/keyrings/nvidia-container-toolkit-keyring.gpg] https://#" > /etc/apt/sources.list.d/nvidia-container-toolkit.list'
        apt_updated=0
        package nvidia-container-toolkit
        ;;
      pacman) package nvidia-container-toolkit ;;
    esac
    if have docker && systemctl cat docker.service >/dev/null 2>&1; then
      root nvidia-ctk runtime configure --runtime=docker
      root systemctl restart docker
    elif have podman; then
      root nvidia-ctk cdi generate --output=/etc/cdi/nvidia.yaml
    fi
  fi
fi

if [ $native = 1 ]; then
  echo "Tools to build on the host:"
  if have rustup; then found rustup; else
    todo rustup
    if [ $dry = 1 ]; then echo "+ curl https://sh.rustup.rs | sh -s -- -y"; else curl -fsSL https://sh.rustup.rs | sh -s -- -y; fi
  fi
  if have uv; then found uv; else
    todo uv
    if [ $dry = 1 ]; then echo "+ curl https://astral.sh/uv/install.sh | sh"; else curl -fsSL https://astral.sh/uv/install.sh | sh; fi
  fi
  if have go-task; then found go-task; else
    todo go-task
    case $system in
      dnf | pacman) package go-task ;;
      brew) package go-task ;;
      apt) root sh -c 'curl -fsSL https://taskfile.dev/install.sh | sh -s -- -d -b /usr/local/bin && ln -sf task /usr/local/bin/go-task' ;;
    esac
  fi
  if have sccache; then found sccache; else todo sccache && package sccache; fi
  if [ $system != brew ]; then
    if have mold; then found mold; else todo mold && package mold; fi
    case $system in
      dnf) echo "Bevy also needs: sudo dnf install gcc-c++ wayland-devel libxkbcommon-devel vulkan-loader" ;;
      apt) echo "Bevy also needs: sudo apt-get install g++ pkg-config libwayland-dev libxkbcommon-dev libvulkan1" ;;
      pacman) echo "Bevy also needs: sudo pacman -S wayland libxkbcommon vulkan-icd-loader" ;;
    esac
  fi
fi

repo=$(cd "$(dirname "$0")/.." && pwd)
if [ -e "$repo/.git" ] && [ -f "$repo/.gitmodules" ]; then
  missing=$(git -C "$repo" submodule status | awk '/^-/ {print $2}')
  if [ -z "$missing" ]; then
    found "the modules in $repo"
  else
    todo "modules:" $missing
    run git -C "$repo" submodule update --init --recursive -- $missing
  fi
fi

echo
echo "Next: scripts/dev.sh up, then scripts/dev.sh shell (or open the folder in VS Code and Reopen in Container)."
