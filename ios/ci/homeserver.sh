#!/bin/sh
set -eu
place=${1:-$RUNNER_TEMP/synapse}
mkdir -p "$place"
python3 -m venv "$place/venv"
"$place/venv/bin/pip" install --quiet matrix-synapse
"$place/venv/bin/python" -m synapse.app.homeserver --server-name localhost --config-path "$place/homeserver.yaml" \
    --data-directory "$place" --generate-config --report-stats=no
cat >>"$place/homeserver.yaml" <<CONFIG
rc_message: {per_second: 1000, burst_count: 10000}
rc_login:
  address: {per_second: 1000, burst_count: 10000}
  account: {per_second: 1000, burst_count: 10000}
  failed_attempts: {per_second: 1000, burst_count: 10000}
rc_registration: {per_second: 1000, burst_count: 10000}
CONFIG
"$place/venv/bin/python" -m synapse.app.homeserver --config-path "$place/homeserver.yaml" --daemonize
until curl -sf http://localhost:8008/health >/dev/null; do sleep 1; done
for name in alice bob; do
    "$place/venv/bin/register_new_matrix_user" -c "$place/homeserver.yaml" -u "$name" -p "$name" --no-admin http://localhost:8008
done
