# The modules, for the scripts that source this file. Each line uses only the lines above it, so modules on one
# line can be released at the same time. `.gitmodules` must name the same ones.
STAGES=(
  "mujoco-sys"
  "engine perception"
  "parts objects"
  "framework"
  "robots-gym"
  "exams"
  "training"
)
read -ra MODULES <<<"${STAGES[*]}"

# The image sets these. For the scripts on the host, the same from the root's .devcontainer/.
devcontainer="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/.devcontainer"
export ROBOTS_HOOKS=${ROBOTS_HOOKS:-$devcontainer/pre-commit.yaml}
export ROBOTS_TASKS=${ROBOTS_TASKS:-$devcontainer/tasks}
export UV_PYTHON=${UV_PYTHON:-$(sed -n -E 's/^ +UV_PYTHON=([0-9.]+).*/\1/p' "$devcontainer/Dockerfile")}
