#!/usr/bin/env bash
# Deploie l'app sur Phobos avec des quadlets podman rootless.
# Lance par le runner auto-heberge, sous l'utilisateur de deploiement, depuis le checkout :
#   deploy/deploy.sh <prefixe-image> <tag>      ex. ghcr.io/owner/itherys-app 1a2b3c4d5e6f
# Les images <prefixe-image>-backend:<tag> et -frontend:<tag> doivent exister en local (build de la CI).
set -euo pipefail

cd "$(dirname "$0")/.."
set -a; . ./.env; set +a

IMAGE_PREFIX=${1:?image prefix required}
TAG=${2:?tag required}

export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
QUADLET_DIR=${XDG_CONFIG_HOME:-$HOME/.config}/containers/systemd
CONF_DIR=$HOME/.config/$APP_NAME
MANIFEST=$QUADLET_DIR/.deployed-by-ci
mkdir -p "$QUADLET_DIR" "$CONF_DIR"

# --- Mot de passe Postgres : secret podman cree une fois (DB_PASSWORD de la CI s'il existe, sinon aleatoire).
# Jamais remplace ensuite : Postgres ne le lit qu'a l'initialisation du volume.
SECRET=$APP_NAME-db-password
if ! podman secret inspect "$SECRET" >/dev/null 2>&1; then
  pw=${DB_PASSWORD:-$(head -c 48 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 32)}
  printf '%s' "$pw" | podman secret create "$SECRET" - >/dev/null
  echo "Created podman secret $SECRET"
fi

# --- Rendu des modeles de quadlets
new=()
for tpl in deploy/quadlets/*; do
  out="$APP_NAME-$(basename "$tpl")"
  sed -e "s|{{APP_NAME}}|$APP_NAME|g" \
      -e "s|{{IMAGE_PREFIX}}|$IMAGE_PREFIX|g" \
      -e "s|{{TAG}}|$TAG|g" \
      -e "s|{{HTTP_PORT}}|$HTTP_PORT|g" \
      -e "s|{{PUBLIC_URL}}|$PUBLIC_URL|g" \
      "$tpl" > "$QUADLET_DIR/$out"
  new+=("$out")
done
cp deploy/Caddyfile "$CONF_DIR/Caddyfile"

# --- Retire les quadlets d'un deploiement precedent qui n'existent plus (ex. apres un renommage)
if [[ -f $MANIFEST ]]; then
  while read -r old; do
    [[ " ${new[*]} " == *" $old "* ]] && continue
    if [[ $old == *.container ]]; then
      systemctl --user stop "${old%.container}.service" || true
    fi
    rm -f "$QUADLET_DIR/$old"
    echo "Removed stale quadlet $old"
  done < "$MANIFEST"
fi
printf '%s\n' "${new[@]}" > "$MANIFEST"

# --- Rechargement et (re)demarrage
systemctl --user daemon-reload
systemctl --user start "$APP_NAME-db.service"
systemctl --user restart "$APP_NAME-backend.service" "$APP_NAME-frontend.service" "$APP_NAME-proxy.service"

# --- Smoke test via le proxy interne (API + base)
for i in $(seq 1 30); do
  if curl -fsS "http://127.0.0.1:$HTTP_PORT/health" >/dev/null 2>&1 \
     && curl -fsS "http://127.0.0.1:$HTTP_PORT/" >/dev/null 2>&1; then
    echo "Deployed $APP_NAME:$TAG - healthy on 127.0.0.1:$HTTP_PORT"
    break
  fi
  if [[ $i == 30 ]]; then
    echo "Echec du health check. Derniers logs :" >&2
    journalctl --user -n 50 --no-pager -u "$APP_NAME-backend.service" -u "$APP_NAME-frontend.service" >&2 || true
    exit 1
  fi
  sleep 2
done

# --- Nettoyage : anciens tags des images de l'app (gardes sur GHCR pour un retour arriere) et couches orphelines
podman images --format '{{.Repository}}:{{.Tag}}' \
  | grep -E "^$IMAGE_PREFIX-(backend|frontend):" \
  | grep -vE ":$TAG$" \
  | xargs -r podman rmi >/dev/null 2>&1 || true
podman image prune -f >/dev/null || true
