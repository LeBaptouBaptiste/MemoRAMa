#!/bin/sh
# Deploiement local sur phobos, lance par le runner auto-heberge (utilisateur non-root, quadlets --user).
# Usage : deploy/deploy.sh <sha>   (depuis la racine du depot)
set -eu

SHA="$1"
IMAGE=localhost/memorama
UNIT=memorama.service
QUADLET_DIR="$HOME/.config/containers/systemd"

# Le service du runner n'a pas de session : systemctl --user a besoin du bus de l'utilisateur (linger actif)
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"

podman build -f Containerfile -t "$IMAGE:$SHA" .

mkdir -p "$QUADLET_DIR"
cp deploy/quadlet/memorama.container deploy/quadlet/memorama.volume "$QUADLET_DIR/"
systemctl --user daemon-reload

if podman image exists "$IMAGE:latest"; then
  podman tag "$IMAGE:latest" "$IMAGE:previous"
fi
podman tag "$IMAGE:$SHA" "$IMAGE:latest"

# Notify=healthy : restart n'aboutit que si le healthcheck passe
if ! systemctl --user restart "$UNIT"; then
  echo "Healthcheck en echec, retour a l'image precedente" >&2
  if podman image exists "$IMAGE:previous"; then
    podman tag "$IMAGE:previous" "$IMAGE:latest"
    systemctl --user restart "$UNIT"
  fi
  exit 1
fi

podman image prune -f >/dev/null
echo "Deploye : $SHA"
