#!/usr/bin/env bash
# The recipe of installation (D-306, D-384): from an ordinary server with
# Debian stable and nothing else, to Uniti OS running, installing every new
# signed build by itself. Run as root, from a copy of this repository:
#
#   sudo deploy/install.sh
#
# Settings, all optional, from the environment:
#   UNITI_BUILDS_URL   where builds are fetched; by default the latest release
#                      of the repository named in config/host.env
#   UNITI_DOMAIN       the server's domain; with one, HTTPS by Caddy, with its
#                      certificate made by itself; without, plain HTTP on port 80
#   UNITI_ROOT_KEY     the root's public key file; by default keys/root.pub
#
# Running it again is safe: it brings the server to the same state.
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(id -u)" == 0 ]] || { echo "run as root" >&2; exit 1; }
. /etc/os-release
[[ "$ID" == debian ]] || { echo "this recipe is for Debian; found $ID" >&2; exit 1; }

# shellcheck source=../config/host.env
. config/host.env
BUILDS_URL="${UNITI_BUILDS_URL:-https://github.com/$HOST_OWNER/$HOST_REPO/releases/latest/download}"
ROOT_KEY="${UNITI_ROOT_KEY:-keys/root.pub}"
[[ -f "$ROOT_KEY" ]] || { echo "no root key at $ROOT_KEY: the keys are not made yet" >&2; exit 1; }
LISTEN=127.0.0.1:8080

echo "== packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends ca-certificates curl openssh-client caddy >/dev/null

echo "== the user and the folders"
id uniti >/dev/null 2>&1 || useradd --system --home-dir /var/lib/uniti --shell /usr/sbin/nologin uniti
install -d -m 0755 /opt/uniti /opt/uniti/releases /usr/local/lib/uniti
install -d -m 0755 /etc/uniti

echo "== the chain of signatures: the root alone is trusted (D-303, D-380)"
printf 'preview-build cert-authority,namespaces="uniti-preview-build" %s\n' \
    "$(cut -d' ' -f1,2 "$ROOT_KEY")" > /etc/uniti/allowed_signers
if [[ -f keys/revoked.krl ]]; then
    install -m 0644 keys/revoked.krl /etc/uniti/revoked.krl
elif [[ ! -f /etc/uniti/revoked.krl ]]; then
    ssh-keygen -q -k -f /etc/uniti/revoked.krl
fi

echo "== settings"
cat > /etc/uniti/update.env <<EOF
BUILDS_URL=$BUILDS_URL
HEALTH_URL=http://$LISTEN/health
EOF
echo "UNITI_LISTEN=$LISTEN" > /etc/uniti/uniti.env

echo "== installing by pull"
install -m 0755 deploy/uniti-update /usr/local/lib/uniti/uniti-update
install -m 0644 deploy/systemd/uniti.service deploy/systemd/uniti-update.service \
    deploy/systemd/uniti-update.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable uniti.service >/dev/null 2>&1
systemctl enable --now uniti-update.timer >/dev/null 2>&1

echo "== HTTPS in front (Caddy)"
if [[ -n "${UNITI_DOMAIN:-}" ]]; then site="$UNITI_DOMAIN"; else site=":80"; fi
cat > /etc/caddy/Caddyfile <<EOF
$site {
    reverse_proxy $LISTEN
}
EOF
systemctl reload-or-restart caddy

echo "== the first build"
systemctl start uniti-update.service || true
systemctl --no-pager --lines=5 status uniti-update.service | tail -n 5 || true
if [[ -f /opt/uniti/current/BUILD ]]; then
    echo "installed: build $(cat /opt/uniti/current/BUILD); health: $(curl -fsS "http://$LISTEN/health")"
else
    echo "no build installed yet: the timer tries again every two minutes"
fi
