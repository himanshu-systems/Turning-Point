#!/usr/bin/env bash
# Makes THIS computer a one-node Virtax cluster for Turning Point.
#
# It is for a computer you can throw away: a free GitHub runner, or a fresh
# Ubuntu 24.04 / 26.04 server with KVM and a kernel of 6.17 or later. It
# installs Virtax and changes network settings. Safe to run twice.
#
# What a program needs to reach the cluster ends up in $TP_LAB/env. The API
# key is never printed.
set -euo pipefail

VIRTAX_VERSION=${VIRTAX_VERSION:-0.1.26} # the same release as the `virtax` crate in Cargo.toml
TP_LAB=${TP_LAB:-$HOME/.turning-point}
POOL_GIB=${POOL_GIB:-24}
RELEASES=https://storage.googleapis.com/virtax-releases
here=$(cd "$(dirname "$0")/.." && pwd)

say() { printf '\n\033[1m== %s\033[0m\n' "$*"; }
die() { echo "lab: $*" >&2; exit 1; }
again() { local n; for n in 5 15 45; do "$@" && return; sleep "$n"; done; "$@"; }

[ -f "$TP_LAB/env" ] && { echo "$TP_LAB/env is there: this computer has its cluster already"; exit 0; }

say "Preflight"
[ "$(uname -m)" = x86_64 ] || die "only tried on x86_64"
command -v apt-get >/dev/null || die "only tried on Ubuntu; on another system follow https://docs.virtax.dev/setup/install"
command -v cargo >/dev/null || echo "note: no cargo here yet. Turning Point itself needs Rust: https://rustup.rs"
sudo -n true 2>/dev/null || die "$(id -un) needs sudo without a password: Virtax's installer uses it"
[ -e /dev/kvm ] || die "no /dev/kvm: this computer cannot run virtual machines (use 'tp demo --backend sim' instead)"
kernel=$(uname -r)
[ "$(printf '%s\n' 6.17 "${kernel%%-*}" | sort -V | head -1)" = 6.17 ] || die "kernel $kernel is older than 6.17"
# An unsigned host module is not loaded under Secure Boot, and the installer would find that out only at the end.
if [ "$(od -An -t u1 -j 4 -N 1 /sys/firmware/efi/efivars/SecureBoot-* 2>/dev/null | tr -d ' ')" = 1 ]; then
  die "Secure Boot is on, and Virtax's host module is not signed: turn it off in the firmware settings"
fi
memory=$(awk '/^MemTotal/{print int($2/1048576)}' /proc/meminfo)
[ "$memory" -ge 7 ] || die "$memory GiB of memory: up to five machines of 1 GiB run at once, so 8 GiB are needed"
free_gib() { df --output=avail -BG /var/lib | tr -dc 0-9; }
# Virtax's worker keeps 20 GiB of the disk free. With less, machine writes wait
# and nothing says why, so refuse here instead of hanging later.
need=$((POOL_GIB + 22))
[ "$(free_gib)" -ge "$need" ] || die "$(free_gib) GiB free at /var/lib, and this needs $need (pool $POOL_GIB + 20 held back by the worker + 2)"
echo "kernel $kernel, $(nproc) cpus, $memory GiB memory, $(free_gib) GiB free"

say "Packages"
need_pkgs=()
command -v jq >/dev/null || need_pkgs+=(jq)
command -v curl >/dev/null || need_pkgs+=(curl)
command -v docker >/dev/null || need_pkgs+=(docker.io)
[ -x /usr/sbin/sshd ] || need_pkgs+=(openssh-server)
[ -e "/lib/modules/$kernel/build" ] || need_pkgs+=("linux-headers-$kernel") # Virtax builds its host module with them
if [ ${#need_pkgs[@]} -gt 0 ]; then
  again sudo apt-get update -qq
  again sudo DEBIAN_FRONTEND=noninteractive NEEDRESTART_SUSPEND=1 apt-get install -y -qq "${need_pkgs[@]}" >/dev/null
fi
docker=docker; docker info >/dev/null 2>&1 || docker="sudo docker"
read -r ip card < <(ip -j route get 1.1.1.1 | jq -r '.[0] | "\(.prefsrc) \(.dev)"')
echo "address $ip on $card"

say "A way in for the installer (SSH to ourselves)"
sudo systemctl start ssh 2>/dev/null || true
install -d -m 700 ~/.ssh
[ -f ~/.ssh/turning-point ] || ssh-keygen -q -t ed25519 -N "" -C turning-point-lab -f ~/.ssh/turning-point
grep -qsFf ~/.ssh/turning-point.pub ~/.ssh/authorized_keys || cat ~/.ssh/turning-point.pub >>~/.ssh/authorized_keys
chmod 600 ~/.ssh/authorized_keys
chmod go-w ~
if ! grep -qs '^Host turning-point-lab$' ~/.ssh/config; then
  cat >>~/.ssh/config <<CFG

Host turning-point-lab
  HostName $ip
  User $(id -un)
  IdentityFile ~/.ssh/turning-point
  IdentitiesOnly yes
  StrictHostKeyChecking accept-new
CFG
  chmod 600 ~/.ssh/config
fi
ssh -o BatchMode=yes turning-point-lab 'sudo -n true' || die "cannot sign in to this computer over SSH"

say "Guest image and guest service, in a registry on this computer"
$docker rm -f tp-registry >/dev/null 2>&1 || true
again $docker pull -q registry:2 >/dev/null
$docker run -d --restart unless-stopped --name tp-registry -p 127.0.0.1:5000:5000 -p "$ip:5000:5000" registry:2 >/dev/null
mkdir -p "$TP_LAB"
build() { BUILDX_NO_DEFAULT_ATTESTATIONS=1 $docker build --progress=plain --target "$1" -t "localhost:5000/tp-$1:1" -f "$here/guest/Dockerfile" "$here" >"$TP_LAB/build-$1.log" 2>&1; }
for image in guest service; do
  again build $image || { tail -40 "$TP_LAB/build-$image.log"; die "the $image image does not build"; }
done
again $docker push -q localhost:5000/tp-guest:1
again $docker push -q localhost:5000/tp-service:1
guest_digest=$($docker inspect --format '{{index .RepoDigests 0}}' localhost:5000/tp-guest:1 | sed 's/.*@//')

say "Virtax $VIRTAX_VERSION"
cd "$TP_LAB"
for file in virtax-install-linux-x86_64; do
  [ -f "$file" ] || again curl -fsSLO "$RELEASES/releases/$VIRTAX_VERSION/$file"
  again curl -fsSL "$RELEASES/releases/$VIRTAX_VERSION/SHA256SUMS" | grep " $file\$" | sha256sum -c --quiet
done
install -m 755 virtax-install-linux-x86_64 virtax-install
curl -fsSL --retry 5 "$RELEASES/install-vx.sh" | VIRTAX_VERSION=$VIRTAX_VERSION sh >/dev/null
export PATH="$HOME/.local/bin:$PATH"

block=10.64.0.0/10 # what machines are given; it must not be this computer's own network
if [[ $ip =~ ^10\.([0-9]+)\. ]] && ((BASH_REMATCH[1] >= 64 && BASH_REMATCH[1] < 128)); then block=10.128.0.0/10; fi
cat >cluster.toml <<TOML
[release]
url = "$RELEASES"
version = "$VIRTAX_VERSION"

[cluster]
ssh = "turning-point-lab"
at = "$ip"
name_servers = ["1.1.1.1", "8.8.8.8"]
addresses = "$block"

[[cluster.ranges]]
name = "ports"
use = "ports"
blocks = ["$ip/32"]
only = [{ from = 30000, to = 32767 }]

[cluster.worker]
outside = "$card"
overcommit = 2.0

# Turning Point's own guest service. Virtax tells it before every capture, so
# the intake is parked and its ledger is on disk when the machine is held
# still, and tells it in every fork, so a fork loses its parent's right to work.
[[cluster.guest_services]]
name = "turning-point"
image = "localhost:5000/tp-service:1"
command = ["/tp-guest", "service"]
hooks = ["before-capture", "after-start-from-point", "after-wake"]

[[control]]
name = "ctl-0"

[[worker]]
name = "worker-0"

[worker.storage.pools.local]
file = "/var/lib/virtax/pool.img"
size = "${POOL_GIB}GiB"
TOML
./virtax-install up cluster.toml --dry-run
./virtax-install up cluster.toml || { echo "lab: the first 'up' did not finish; the installer is made to be run again"; ./virtax-install up cluster.toml; }

umask 077
cat >env.new <<ENV
export VIRTAX_API=$ip
export VIRTAX_API_KEY="\$(cat "$TP_LAB/.virtax-state/api-key")"
export TP_GUEST_IMAGE=$ip:5000/tp-guest:1
export TP_GUEST_IMAGE_DIGEST=$guest_digest # written into every journal
export PATH="$HOME/.local/bin:\$PATH"
ENV
. ./env.new
echo unused | vx registry-credential create "$ip:5000" --username unused --password-stdin >/dev/null
mv env.new env

say "The cluster is ready"
vx version || true
vx node list
echo
echo "Next:  . $TP_LAB/env && cargo run --release -p tp -- selftest --backend virtax"
