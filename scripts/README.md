# Scripts

This directory contains helpers and scripts to test, build and lint the platform.

## Conventions

Every script should start with the following lines:

```sh
#!/usr/bin/env bash
set -e

GIT_ROOT=$(git rev-parse --show-toplevel)
cd "$GIT_ROOT"
```

This is to make sure the scripts can be run from anywhere and will exit on error.

## Git Hooks

The git hooks are located in [git_hooks](./git_hooks). Run the [git_hooks/setup.sh](./git_hooks/setup.sh) to enable them in the project. We use a symlink to allow to edit the hooks without having to re-run the script on modification.

## Tests

Every `test_*.sh` script is used in the `pre-push` hook or can be used as a standalone to test the platform. For example:

- Unit tests
- End-to-end tests of the backend binary
- Coverage
- Dependencies CVEs
- Licences compliance
- Linter results
- Infrastructure manifests

### Arguments

With no argument, a script checks everything, which is what the `pre-push` hook runs. The CI
splits that work across jobs with different triggers, so some scripts take a narrower scope:

- A section: `test_lint_backend.sh`, `test_lint_frontend.sh`, `test_cve.sh` and `test_licenses.sh` take `backend` or `frontend`,
  and `test_lint_infra.sh` takes `docker`, `compose` or `kubernetes`.
- A list of files: `test_lint_doc.sh` and `test_lint_cicd.sh` check only the files they are given.

[`list_changed_files.sh`](./list_changed_files.sh) prints the files a branch changed since it left
the default branch, filtered by globs in the syntax of GitLab's `rules:changes`, from the git
root. It is the one script that does not move to the git root: its output is relative to the
current directory.

### End-to-end tests

[`test_e2e.sh`](./test_e2e.sh) runs the `backend` binary against Postgres, Redis, Keycloak and
stripe-mock containers. It needs a running Docker daemon, and Keycloak takes a few seconds to boot.
It is also part of `test_units.sh`, which runs every test of the workspace. Arguments go to the
test binary, so `./scripts/test_e2e.sh card_setup` runs one scenario. See
[crates/binaries/backend/tests](../crates/binaries/backend/tests/README.md).

### CI images and release images

- [`update_ci_image_tags.sh`](./update_ci_image_tags.sh) writes the tag of each
  `infrastructure/docker/ci_<name>` image, the hash of its files, into the GitLab entry point.
  Run it after changing a CI image directory. `--check` fails on a stale tag instead, and
  `test_lint_cicd.sh` runs it.
- [`build_release_image.sh`](./build_release_image.sh) builds and pushes a release image from
  the CI. It reads the `CI_*` variables GitLab sets, so it is not meant to run on a laptop.

### Dependency advisories

[`test_cve.sh`](./test_cve.sh) reports, it does not gate: it prints every advisory `cargo audit`
and `bun-audit` find and still exits 0. Advisories land in transitive dependencies, so the fix is
usually an upstream release rather than a commit here, and one published overnight should not stop
a push. Read its output and upgrade whatever has a fixed release.

### Infrastructure

[`test_lint_infra.sh`](./test_lint_infra.sh) checks every Dockerfile with `docker build --check`,
merges the Compose manifests with all profiles through `docker compose config`, and builds both
Kustomize overlays through `kubeconform`. None of it starts a container.

The Kubernetes part needs `kustomize` and `kubeconform`, which are not needed anywhere else in the
project. The script skips that part when they are missing rather than failing the `pre-push` hook,
so install them to get the full check:

```sh
go install sigs.k8s.io/kustomize/kustomize/v5@latest
go install github.com/yannh/kubeconform/cmd/kubeconform@latest
```

### Nix

[`test_lint_nix.sh`](./test_lint_nix.sh) checks every `.nix` file: `nixfmt` for formatting, `statix`
for anti-patterns, `deadnix` for unused bindings and arguments, then `nix flake check --no-build`
to evaluate every flake output without building it.

It evaluates the outputs one by one rather than running `nix flake check`, which takes every node
down to its `system.build.toplevel` and trips the assertion `base.nix` makes on
`infrastructure/nix/prod/authorized_keys`. That file is provisioned per machine and absent from a
fresh clone, so the nodes are evaluated with a lint-only key: everything except the key itself is
checked here, and the real one is what `nix build .#nixosConfigurations.<node>...` verifies at
deploy time. See [../infrastructure/nix/prod](../infrastructure/nix/prod).

All four come from the development shell, so the script skips itself when `nixfmt` is missing rather
than failing the `pre-push` hook of a developer who does not use Nix:

```sh
nix develop -c ./scripts/test_lint_nix.sh
```

## Build

Every `build_*.sh` script is used to build either the docker containers, the backend, the frontend or any other thing that needs to be built.

### The frontend API SDK

[`build_frontend_api_sdk.sh`](./build_frontend_api_sdk.sh) regenerates `frontend/src/api/generated/`
from the OpenAPI document the `api` crate emits. Run it after any change under `crates/api`, and
commit the generated folder — `frontend/openapi.json` is a build artifact and is gitignored.

[`test_openapi.sh`](./test_openapi.sh) is the matching gate: it fails when the committed SDK no
longer matches the router. Both need cargo *and* bun, which is why the check is not part of
`test_lint_frontend.sh`. Pass `--from <document>` to either one to skip cargo and use a
document [`build_openapi.sh`](./build_openapi.sh) wrote earlier, as the CI does.

`build_openapi.sh` runs the generator in a scrubbed environment: the backend reads generic
variables such as `PORT` or `DEBUG`, and their values reach the document. Only the toolchain
variables survive (`CARGO_*`, `RUSTC_*`, `RUSTFLAGS`, `SCCACHE_*`, cargo-llvm-cov's), so a build
under coverage or sccache still reuses what they compiled.
