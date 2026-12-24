# edge-computing-poc

## Local k3s cluster

A single-node k3s cluster running in one Docker container.

Start it and wait until the node is ready:

```bash
docker compose up -d --wait
```

Export the admin kubeconfig (gitignored) and use it:

```bash
(umask 077 && docker compose exec -T k3s cat /etc/rancher/k3s/k3s.yaml > kubeconfig)
export KUBECONFIG=$PWD/kubeconfig
kubectl get nodes
```

Or skip the host `kubectl`: `docker compose exec k3s kubectl get nodes`.

| Host address     | Purpose                 |
| ---------------- | ----------------------- |
| `127.0.0.1:6443` | Kubernetes API          |
| `127.0.0.1:8080` | Ingress HTTP (Traefik)  |
| `127.0.0.1:8443` | Ingress HTTPS (Traefik) |

Stop it with `docker compose down`, which keeps the cluster state. Add `-v` to
delete the state too; export the kubeconfig again after that.

The container is privileged, so use this for local development only.

## hello-api

A Rust (axum + rustls) JSON API in [hello-api](hello-api) that serves HTTPS
itself. Traefik passes the TLS connection through to the pod by SNI, so traffic
stays encrypted all the way to the service.

Build the image, load it into k3s and deploy it (also starts the cluster if
needed; rerun after code changes):

```bash
./hello-api/deploy.sh
```

Call it, trusting the generated self-signed development certificate:

```bash
curl --cacert hello-api/certs/tls.crt https://hello.localhost:8443/
```

| Path       | Response                      |
| ---------- | ----------------------------- |
| `/`        | `{"message":"Hello, world!"}` |
| `/healthz` | `ok`                          |

To run it without the cluster, on port 9443:

```bash
cd hello-api && ./gen-cert.sh && LISTEN_ADDR=127.0.0.1:9443 cargo run
```
