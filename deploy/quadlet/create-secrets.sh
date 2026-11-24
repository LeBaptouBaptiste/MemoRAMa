#!/usr/bin/env bash
# Cree les secrets Podman d'itherys-app s'ils manquent. A lancer une fois sur Phobos : sudo bash create-secrets.sh
# Le mot de passe est genere ici et va directement dans Podman : rien n'est affiche ni ecrit sur disque.
# Rejouable : des secrets deja presents sont laisses tels quels, jamais ecrases.
set -euo pipefail

readonly APP=itherys-app
readonly SECRETS=("$APP-db-password" "$APP-connection-string")

if [[ $EUID -ne 0 ]]; then
  echo "A lancer en root (sudo) : les conteneurs tournent sous le Podman de root." >&2
  exit 1
fi

# Les deux secrets portent le meme mot de passe : tous deux presents, on passe ; un seul, on s'arrete.
present=0
for name in "${SECRETS[@]}"; do
  if podman secret exists "$name"; then
    present=$((present + 1))
  fi
done

if ((present == ${#SECRETS[@]})); then
  echo "Deja presents : ${SECRETS[*]}"
  exit 0
fi
if ((present > 0)); then
  echo "Secrets incomplets (${SECRETS[*]}) : supprimer celui qui reste avant de relancer." >&2
  exit 1
fi

db_password=$(openssl rand -hex 32)
printf '%s' "$db_password" | podman secret create "$APP-db-password" - > /dev/null
printf 'Host=%s-db;Database=app;Username=app;Password=%s' "$APP" "$db_password" \
  | podman secret create "$APP-connection-string" - > /dev/null
unset db_password

echo "Secrets crees : ${SECRETS[*]}"
