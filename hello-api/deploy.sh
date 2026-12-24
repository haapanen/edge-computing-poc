#!/usr/bin/env bash
# Build hello-api and deploy it to the k3s cluster from ../compose.yaml.
set -euo pipefail
cd "$(dirname "$0")/.."

docker compose up -d --wait
(umask 077 && docker compose exec -T k3s cat /etc/rancher/k3s/k3s.yaml > kubeconfig)
export KUBECONFIG="$PWD/kubeconfig"

hello-api/gen-cert.sh

docker build -t hello-api:dev hello-api
docker save hello-api:dev | docker compose exec -T k3s ctr images import -

kubectl apply -f hello-api/k8s/namespace.yaml
kubectl -n hello-api create secret tls hello-api-tls \
  --cert=hello-api/certs/tls.crt --key=hello-api/certs/tls.key \
  --dry-run=client -o yaml | kubectl apply -f -
kubectl apply -f hello-api/k8s/hello-api.yaml

# The tag never changes, so restart to pick up a new image or certificate.
kubectl -n hello-api rollout restart deployment/hello-api
kubectl -n hello-api rollout status deployment/hello-api --timeout=120s
