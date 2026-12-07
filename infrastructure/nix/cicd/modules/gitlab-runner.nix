{ config, lib, ... }:

let
  cfg = config.app.runner.gitlab;
  cacheDirectory = "${config.app.runner.cache.directory}/gitlab";
  metricsAddress = "127.0.0.1:9252";

  dockerRunner = {
    executor = "docker";
    dockerImage = cfg.defaultImage;
    dockerPullPolicy = "if-not-present";
    dockerVolumes = [ "${cacheDirectory}:/cache" ];
    limit = cfg.concurrentJobs;
    registrationFlags = [
      "--docker-services-security-opt seccomp:unconfined"
      "--docker-services-security-opt apparmor:unconfined"
    ];
  };
in
{
  options.app.runner.gitlab = {
    concurrentJobs = lib.mkOption {
      type = lib.types.ints.positive;
      default = 2;
      description = "Jobs the machine runs at once, across both runners.";
    };

    defaultImage = lib.mkOption {
      type = lib.types.str;
      default = "alpine:3.22";
      description = "Image of a job that names none.";
    };
  };

  config = {
    services.gitlab-runner = {
      enable = true;
      gracefulTermination = true;
      gracefulTimeout = "1h";

      settings = {
        concurrent = cfg.concurrentJobs;
        check_interval = 3;
        log_format = "json";
        listen_address = metricsAddress;
      };

      services = {
        docker = dockerRunner // {
          authenticationTokenConfigFile = "/var/lib/secrets/gitlab-runner-docker.env";
        };

        privileged = dockerRunner // {
          authenticationTokenConfigFile = "/var/lib/secrets/gitlab-runner-privileged.env";
          dockerPrivileged = true;
        };
      };
    };

    systemd.tmpfiles.rules = [ "d ${cacheDirectory} 0755 root root -" ];

    environment.etc."alloy/gitlab_runner.alloy".source = ../../../configs/alloy/gitlab_runner.alloy;
  };
}
