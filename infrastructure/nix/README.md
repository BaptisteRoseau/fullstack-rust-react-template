# Nix

Nix manifests, split by what they are used for:

- [dev](./dev) holds the packages the root `flake.nix` development shell needs and that nixpkgs
  does not provide, such as `sql-gen`.
- [prod](./prod) holds the manifests building the NixOS image for production nodes.
- [cicd](./cicd/README.md) holds the manifests building the NixOS image for CI runners.

## Conventions

If a service should be present once on every node (ex. Grafana Alloy, Kubernetes), include it into the NixOS image.

Otherwise, the service belongs to [Kubernetes manifests](../kubernetes).

## Services

Each production node includes at least the following services:

- fail2ban
- Kubernetes
- Grafana Alloy (system, journal and Kubernetes logs and metrics, see [prod](./prod/README.md#monitoring))

### Network Management

Port that are not supposed to be exposed are muted: they don't answer to network calls.

This bothers `nmap` recognitions since the client has to wait for a response for each port instead of having a connection denied directly.
