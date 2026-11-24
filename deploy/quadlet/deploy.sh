#!/usr/bin/env bash
# Deploie une version d'itherys-app sur Phobos. Installe en /usr/local/sbin/itherys-app-deploy (root:root, 0755) :
# c'est la seule commande que le runner GitHub peut lancer en sudo (deploy.yml).
#   printf '%s' "$GITHUB_TOKEN" | sudo /usr/local/sbin/itherys-app-deploy <sha-du-commit> <utilisateur-github>
# Tire les images du commit, les tague latest et redemarre l'API et le front. En cas d'echec, les images
# precedentes reprennent le tag latest et les services repartent dessus.
set -euo pipefail

readonly REGISTRY=ghcr.io
readonly IMAGES=(ghcr.io/lebaptoubaptiste/itherys-app-api ghcr.io/lebaptoubaptiste/itherys-app-web)
readonly SERVICES=(itherys-app-api.service itherys-app-web.service)

if [[ $# -ne 2 || ! $1 =~ ^[0-9a-f]{40}$ || ! $2 =~ ^[A-Za-z0-9][A-Za-z0-9-]{0,38}$ ]]; then
  echo "Usage : printf '%s' \"\$TOKEN\" | $0 <sha-du-commit> <utilisateur-github>" >&2
  exit 2
fi
readonly SHA=$1
readonly ACTOR=$2

# Identifiants GHCR dans un fichier temporaire, supprime en sortie : rien ne reste dans la config de root.
authdir=$(mktemp -d)
trap 'rm -rf "$authdir"' EXIT
readonly authfile=$authdir/auth.json
podman login --authfile "$authfile" --username "$ACTOR" --password-stdin "$REGISTRY" > /dev/null

declare -A previous
for image in "${IMAGES[@]}"; do
  podman pull --quiet --authfile "$authfile" "$image:$SHA" > /dev/null
  previous[$image]=$(podman image inspect --format '{{.Id}}' "$image:latest" 2> /dev/null || true)
done

for image in "${IMAGES[@]}"; do
  podman tag "$image:$SHA" "$image:latest"
done

# Notify=healthy : le redemarrage n'aboutit qu'une fois les healthchecks au vert (migrations EF comprises).
if ! systemctl restart "${SERVICES[@]}"; then
  echo "Redemarrage en echec : retour aux images precedentes." >&2
  for image in "${IMAGES[@]}"; do
    if [[ -n ${previous[$image]} ]]; then
      podman tag "${previous[$image]}" "$image:latest"
    fi
  done
  systemctl restart "${SERVICES[@]}" || true
  # Le tag SHA disparait, et avec lui l'image du commit si plus rien ne l'utilise.
  for image in "${IMAGES[@]}"; do
    podman rmi "$image:$SHA" > /dev/null || true
  done
  exit 1
fi

# Le tag SHA ne sert qu'au tirage ; l'ancienne version, plus utilisee, est supprimee.
for image in "${IMAGES[@]}"; do
  podman untag "$image:$SHA" "$image:$SHA"
  current=$(podman image inspect --format '{{.Id}}' "$image:latest")
  if [[ -n ${previous[$image]} && ${previous[$image]} != "$current" ]]; then
    podman rmi "${previous[$image]}" > /dev/null || echo "Ancienne image de $image conservee (encore utilisee)." >&2
  fi
done

echo "itherys-app deploye : $SHA"
