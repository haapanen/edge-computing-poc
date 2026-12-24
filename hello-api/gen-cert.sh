#!/usr/bin/env bash
# Create a self-signed development certificate in certs/, unless the current
# one is still valid for at least a week.
set -euo pipefail
cd "$(dirname "$0")"

if [[ -f certs/tls.key ]] &&
  openssl x509 -in certs/tls.crt -noout -checkend 604800 >/dev/null 2>&1; then
  exit 0
fi

umask 077
mkdir -p certs
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
  -days 365 -subj "/CN=hello.localhost" \
  -addext "subjectAltName=DNS:hello.localhost,DNS:localhost,DNS:hello-api.hello-api.svc,DNS:hello-api.hello-api.svc.cluster.local" \
  -keyout certs/tls.key -out certs/tls.crt 2>/dev/null
echo "created certs/tls.crt"
