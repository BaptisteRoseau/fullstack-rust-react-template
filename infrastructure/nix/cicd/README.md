# CI/CD Runners

NixOS configurations for the machines running CI jobs. Each one pulls jobs from GitLab and runs
them in Docker containers, keeps its disk clean on its own, and reports to the same Loki and
Prometheus as the [production nodes](../prod/README.md).

**GitHub Actions runners are not implemented yet.** The modules are split so a
`github-runner.nix` can be imported next to `gitlab-runner.nix` on the same machine, sharing
Docker, the cache and the monitoring.

A runner reuses `base.nix` and `hardening.nix` from [prod/modules](../prod/modules), so it has the
same admin user, SSH settings and `authorized_keys` file. It does **not** run k3s.

## Layout

```txt
cicd/
├── modules/
│   ├── docker.nix          # Docker engine, image usage tracking, daily cleanup
│   ├── cache.nix           # Host directory of the job caches, and its cleanup
│   ├── monitoring.nix      # Grafana Alloy: host, journal and container metrics
│   ├── gitlab-runner.nix   # The GitLab runners, imported by the hosts that run GitLab jobs
│   └── <name>.sh           # Scripts the modules wrap, linted by shellcheck
└── hosts/
    └── <hostname>/         # Same shape as prod/hosts
```

The root [flake.nix](../../../flake.nix) imports `docker.nix`, `cache.nix` and `monitoring.nix`
into every machine listed in `runners`, then the host directory. The host picks which CI
provider it serves by importing its runner module, as a production host picks its k3s role.

The conventions of [prod](../prod/README.md#conventions) hold here too: hosts hold only machine
facts, modules declare an `app.runner.*` option for anything a host may change.

| Option | Default | Used for |
| --- | --- | --- |
| `app.runner.gitlab.concurrentJobs` | `2` | Jobs the machine runs at once |
| `app.runner.gitlab.defaultImage` | `alpine:3.22` | Image of a job that names none |
| `app.runner.cache.directory` | `/var/cache/ci` | Where the job caches live |
| `app.runner.cache.maxSizeGiB` | `50` | Size the cache is brought back under |
| `app.runner.cache.maxAgeDays` | `14` | Days a cache file may stay unread |
| `app.runner.docker.imageRetentionDays` | `7` | Days an image may stay unused |

## GitLab runners

[gitlab-runner.nix](./modules/gitlab-runner.nix) registers two runners with the Docker executor,
matching the two kinds of jobs in [cicd/gitlab](../../cicd/gitlab/README.md#runners):

| Runner | Privileged | Tag to set in GitLab | Runs |
| --- | --- | --- | --- |
| `docker` | no | none, "Run untagged jobs" checked | every job, including the rootless BuildKit image builds |
| `privileged` | yes | `privileged` | the `.docker-daemon` jobs, which start `docker:dind` |

- **Tags and "Run untagged jobs" are set in GitLab**, when the runner is created. With
  authentication tokens, the registration cannot set them, and the NixOS module ignores
  `tagList`.
- **Services run with seccomp and AppArmor unconfined** on both runners, so rootless BuildKit can
  create its user namespace without a privileged runner.
- **Images are pulled `if-not-present`.** Every image of the pipeline is pinned to an immutable
  tag, so pulling again only costs bandwidth and registry rate limits. A job on this machine can
  use an image another project pulled, so share a machine only between trusted projects.
- **Stopping the runner waits for the running jobs**, up to one hour, then kills them. A
  `nixos-rebuild switch` that changes the runner therefore takes up to that long.

## Cache

GitLab's cache archives live on the host, in `<cache directory>/gitlab`, mounted as `/cache` in
every job. No S3 server is needed, but the cache is **local to the machine**: a job landing on
another runner machine starts with an empty cache.

`ci-cache-cleanup` runs every hour:

1. It removes the files nobody read for `maxAgeDays`. Reading a cache updates its access time,
    so a cache that branches only pull stays alive.
2. If the directory is still over `maxSizeGiB`, it removes the least recently read files until
    it fits.

Access times are only kept when the filesystem is mounted with `relatime`, the NixOS default.
**With `noatime`, every cache looks unread since its creation** and expires after `maxAgeDays`
even when used daily.

Every project can read every other project's cache through this directory, as with the images.

## Docker cleanup

`docker-cleanup` runs every day and removes stopped containers, unused volumes and networks,
dangling images, build cache older than a day, and **images unused for
`imageRetentionDays`**.

Docker does not record when an image was last used, and pruning by creation date would delete a
pinned image built months ago every day, then pull it again for the next job. So
`docker-record-image-usage` follows Docker's events and touches
`/var/lib/docker-image-usage/<image id>` each time a container is created from an image. The
cleanup removes the images whose file is older than the retention. An image with no file, such as
one present before the first run, gets one and a full retention period.

Things to know about the Docker setup:

- **Container logs use the `local` driver, not journald**, the NixOS default. Job output written
  to stderr would otherwise reach the journal at the error priority, and
  [journal.alloy](../../configs/alloy/journal.alloy) would ship it to Loki.
- **The containerd image store is disabled.** Docker 29 enables it on new installs, and the
  cleanup and cAdvisor are written against the classic store.
- **Unused volumes are all removed**, not only the runner's, because nothing else on a runner
  machine keeps data in a volume. The next job clones the repository again.

## Monitoring

[monitoring.nix](./modules/monitoring.nix) runs Alloy with these files of
[configs/alloy](../../configs/alloy):

| File | Collects |
| --- | --- |
| `outputs.alloy`, `host.alloy`, `journal.alloy` | Same as on the [production nodes](../prod/README.md#monitoring) |
| `docker.alloy` | Docker engine metrics, and cAdvisor metrics of every container, labelled with its GitLab job |
| `gitlab_runner.alloy` | The runner's metrics (jobs, durations, failures, queue) and its own log, added by `gitlab-runner.nix` |

- **Container metrics carry `gitlab_job_id`, `gitlab_project_id`, `gitlab_pipeline_id`,
  `gitlab_job_ref`, `gitlab_job_url` and `gitlab_type`**, copied from the labels GitLab Runner
  puts on its containers. `gitlab_type` tells the job's container from its services and helper.
- **Job output is not collected.** It stays in GitLab, which masks the secret variables. The raw
  container logs do not.
- **Alloy listens on `127.0.0.1:12345` only**: a runner is not part of an Alloy cluster and opens
  no port besides SSH.

## Secrets

Same rules as [prod](../prod/README.md#secrets). A runner reads:

| File | Holds |
| --- | --- |
| `/var/lib/secrets/gitlab-runner-docker.env` | `CI_SERVER_URL` and `CI_SERVER_TOKEN` of the `docker` runner |
| `/var/lib/secrets/gitlab-runner-privileged.env` | `CI_SERVER_URL` and `CI_SERVER_TOKEN` of the `privileged` runner |
| `/var/lib/secrets/alloy.env` | `LOKI_URL` and `PROMETHEUS_URL` |

The tokens start with `glrt-`, given by GitLab when the runner is created in the project or group
settings. A missing file makes `gitlab-runner` fail at start; a missing `alloy.env` stops Alloy.

## Build and Install

Same commands as [prod](../prod/README.md#build-and-install), with the runner's hostname:

```sh
nix build .#nixosConfigurations.runner-01.config.system.build.toplevel
nix run github:nix-community/nixos-anywhere -- --flake .#runner-01 root@<address>
```

Docker images and the cache share the root disk: keep `maxSizeGiB` well under the disk size, and
leave room for the images of the pipeline.

## Rules

- A runner machine runs CI jobs only, never production workloads: a job of the `privileged`
  runner can take over the host.
- Never commit a runner token. Tokens are files on the machine.
- Never mount the host Docker socket into jobs. Jobs needing Docker use the `privileged` runner and
  `docker:dind`.
