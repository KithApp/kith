#!/bin/sh
set -eu
cd "$(dirname "$0")"
hs=http://localhost:8008
until curl -sf "$hs/health" >/dev/null; do sleep 1; done
register() { docker compose exec -T synapse register_new_matrix_user -c /config/homeserver.yaml -u "$1" -p "$1" "$2" http://localhost:8008; }
register alice --admin
register bob --no-admin
login() { curl -sf "$hs/_matrix/client/v3/login" -d "{\"type\":\"m.login.password\",\"identifier\":{\"type\":\"m.id.user\",\"user\":\"$1\"},\"password\":\"$1\"}" | jq -r .access_token; }
alice=$(login alice)
bob=$(login bob)
room=$(curl -sf -H "Authorization: Bearer $alice" "$hs/_matrix/client/v3/createRoom" -d '{"name":"General","preset":"private_chat","invite":["@bob:localhost"]}' | jq -r .room_id)
curl -sf -H "Authorization: Bearer $bob" "$hs/_matrix/client/v3/rooms/$room/join" -d '{}' >/dev/null
n=0
send() { n=$((n + 1)); curl -sf -X PUT -H "Authorization: Bearer $1" "$hs/_matrix/client/v3/rooms/$room/send/m.room.message/seed$n" -d "{\"msgtype\":\"m.text\",\"body\":\"$2\"}" >/dev/null; }
send "$alice" "Hi Bob, welcome to the test room."
send "$bob" "Thanks Alice. Can you see this?"
send "$alice" "Yes, it shows up fine."
send "$bob" "Great, the client has some history now."
send "$alice" "Let's keep testing."
echo "Seeded $room"
