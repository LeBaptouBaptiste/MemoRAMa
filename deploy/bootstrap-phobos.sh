#!/usr/bin/env bash
# Preparation unique de Phobos, a lancer en root :
#   sudo ./bootstrap-phobos.sh <url-du-repo> <token-runner> [utilisateur]
#   ex. sudo ./bootstrap-phobos.sh https://github.com/OWNER/REPO AXXXXXXXX itherys
# <token-runner> : repo GitHub > Settings > Actions > Runners > New self-hosted runner (valable 1 h).
#
# Cree un utilisateur de deploiement non-root, installe podman, active le linger (ses services
# survivent a la deconnexion et au reboot) et installe le runner GitHub en service systemd *user*.
# Idempotent : peut etre relance sans risque.
set -euo pipefail

REPO_URL=${1:?repo url required}
RUNNER_TOKEN=${2:?runner registration token required}
DEPLOY_USER=${3:-itherys}
RUNNER_NAME=${RUNNER_NAME:-phobos}
RUNNER_LABELS=${RUNNER_LABELS:-phobos}

[[ $EUID -eq 0 ]] || { echo "Run as root" >&2; exit 1; }

echo "==> Packages"
if command -v apt-get >/dev/null; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -q
  apt-get install -yq podman git curl jq uidmap dbus-user-session
elif command -v dnf >/dev/null; then
  dnf install -y podman git curl jq
else
  echo "Unsupported distro: install podman git curl jq manually" >&2; exit 1
fi
podman --version  # les quadlets demandent podman >= 4.4

echo "==> Deploy user '$DEPLOY_USER'"
id "$DEPLOY_USER" >/dev/null 2>&1 || useradd --create-home --shell /bin/bash "$DEPLOY_USER"
grep -q "^$DEPLOY_USER:" /etc/subuid || usermod --add-subuids 200000-265535 "$DEPLOY_USER"
grep -q "^$DEPLOY_USER:" /etc/subgid || usermod --add-subgids 200000-265535 "$DEPLOY_USER"
loginctl enable-linger "$DEPLOY_USER"

USER_UID=$(id -u "$DEPLOY_USER")
USER_HOME=$(getent passwd "$DEPLOY_USER" | cut -d: -f6)
for _ in $(seq 1 20); do [[ -S /run/user/$USER_UID/bus ]] && break; sleep 0.5; done

as_user() {
  runuser -u "$DEPLOY_USER" -- env HOME="$USER_HOME" \
    XDG_RUNTIME_DIR="/run/user/$USER_UID" \
    DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$USER_UID/bus" "$@"
}

echo "==> GitHub Actions runner"
RUNNER_DIR=$USER_HOME/actions-runner
case $(uname -m) in
  x86_64) ARCH=x64 ;; aarch64) ARCH=arm64 ;; *) echo "Unsupported arch" >&2; exit 1 ;;
esac
if [[ ! -x $RUNNER_DIR/run.sh ]]; then
  VERSION=$(curl -fsSL https://api.github.com/repos/actions/runner/releases/latest | jq -r .tag_name | sed 's/^v//')
  as_user mkdir -p "$RUNNER_DIR"
  curl -fsSL "https://github.com/actions/runner/releases/download/v$VERSION/actions-runner-linux-$ARCH-$VERSION.tar.gz" \
    | as_user tar -xz -C "$RUNNER_DIR"
  "$RUNNER_DIR/bin/installdependencies.sh"
fi
if [[ ! -f $RUNNER_DIR/.runner ]]; then
  as_user bash -c "cd '$RUNNER_DIR' && ./config.sh --unattended --replace \
    --url '$REPO_URL' --token '$RUNNER_TOKEN' --name '$RUNNER_NAME' --labels '$RUNNER_LABELS'"
fi

as_user mkdir -p "$USER_HOME/.config/systemd/user"
as_user tee "$USER_HOME/.config/systemd/user/github-runner.service" >/dev/null <<'EOF'
[Unit]
Description=GitHub Actions runner
After=network-online.target

[Service]
WorkingDirectory=%h/actions-runner
ExecStart=%h/actions-runner/run.sh
Restart=always
KillMode=process
KillSignal=SIGTERM
TimeoutStopSec=5min

[Install]
WantedBy=default.target
EOF
as_user systemctl --user daemon-reload
as_user systemctl --user enable --now github-runner.service

echo
echo "Done. Runner '$RUNNER_NAME' (labels: self-hosted,$RUNNER_LABELS) runs as $DEPLOY_USER."
echo "Logs: sudo -u $DEPLOY_USER XDG_RUNTIME_DIR=/run/user/$USER_UID journalctl --user -fu github-runner"
