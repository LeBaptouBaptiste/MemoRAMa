#!/bin/sh
# Défi dRAMe : prouve que l'image tourne sans aucun réseau, durcie comme en production,
# et qu'elle tient dans son budget de taille.
#
#   sh scripts/offline-test.sh                      # construit local/memorama:offline puis le teste
#   IMAGE=local/memorama:dev BUILD=0 sh scripts/offline-test.sh
#   ENGINE=podman sh scripts/offline-test.sh
#   Sous Git Bash (Windows) : prefixer par MSYS_NO_PATHCONV=1
#
# Le conteneur démarre avec --network none (aucune interface hormis loopback), système de
# fichiers en lecture seule, aucune capability et no-new-privileges. La sonde est le binaire
# lui-même (`/memorama healthcheck`) : l'image scratch n'a ni shell ni curl.
set -eu

cd "$(dirname "$0")/.."

ENGINE=${ENGINE:-docker}
IMAGE=${IMAGE:-local/memorama:offline}
BUILD=${BUILD:-1}
# Budget : au-dela, la PR echoue (regression de taille a justifier). Le serveur MCP (rmcp)
# pese a lui seul environ 1,8 Mo decompresses, 0,5 Mo a telecharger.
MAX_IMAGE_BYTES=${MAX_IMAGE_BYTES:-6000000}
NAME=memorama-offline-$$
HEALTH_TRIES=20

cleanup() { "$ENGINE" rm -f "$NAME" >/dev/null 2>&1 || true; }
trap cleanup EXIT

if [ "$BUILD" = 1 ]; then
  "$ENGINE" build -q -f Containerfile -t "$IMAGE" . >/dev/null
fi

size=$("$ENGINE" image inspect --format '{{.Size}}' "$IMAGE")
echo "Image $IMAGE : $size octets (budget $MAX_IMAGE_BYTES)"
if [ "$size" -gt "$MAX_IMAGE_BYTES" ]; then
  echo "ECHEC : l'image depasse son budget de taille" >&2
  exit 1
fi

# /data en tmpfs : le volume de production, sans rien laisser sur la machine
"$ENGINE" run -d --name "$NAME" --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges --tmpfs /data:uid=65534,gid=65534 "$IMAGE" >/dev/null

network=$("$ENGINE" inspect --format '{{.HostConfig.NetworkMode}}' "$NAME")
[ "$network" = none ] || { echo "ECHEC : reseau $network au lieu de none" >&2; exit 1; }

i=0
until "$ENGINE" exec "$NAME" /memorama healthcheck; do
  i=$((i + 1))
  if [ "$i" -ge "$HEALTH_TRIES" ]; then
    echo "ECHEC : /health ne repond pas hors ligne" >&2
    "$ENGINE" logs "$NAME" >&2
    exit 1
  fi
  sleep 1
done

# Hors ligne, tout le musee doit repondre : front embarque, API et collection en ROM
for path in / /0x1F /api/cells /api/cells/0x01; do
  if ! "$ENGINE" exec "$NAME" /memorama healthcheck "$path"; then
    echo "ECHEC : $path ne repond pas hors ligne" >&2
    exit 1
  fi
done

# Un 200 sur ces chemins attire les robots, meme si la reponse n'est que la page d'accueil
for path in /.env /.git/config /wp-admin/ /admin; do
  if "$ENGINE" exec "$NAME" /memorama healthcheck "$path"; then
    echo "ECHEC : $path repond 200" >&2
    exit 1
  fi
done

echo "OK : front, API et ROM repondent sans reseau, en lecture seule et sans capability"
