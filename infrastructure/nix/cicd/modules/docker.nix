{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.app.runner.docker;
  imageUsageDirectory = "/var/lib/docker-image-usage";

  recordImageUsage = pkgs.writeShellApplication {
    name = "docker-record-image-usage";
    runtimeInputs = [
      config.virtualisation.docker.package
      pkgs.coreutils
    ];
    text = builtins.readFile ./docker-record-image-usage.sh;
  };

  cleanup = pkgs.writeShellApplication {
    name = "docker-cleanup";
    runtimeInputs = [
      config.virtualisation.docker.package
      pkgs.coreutils
      pkgs.findutils
    ];
    text = builtins.readFile ./docker-cleanup.sh;
  };
in
{
  options.app.runner.docker = {
    imageRetentionDays = lib.mkOption {
      type = lib.types.ints.positive;
      default = 7;
      description = "Days an image can stay unused before the daily cleanup removes it.";
    };

    cleanupDates = lib.mkOption {
      type = lib.types.str;
      default = "daily";
      description = "When the cleanup runs, in the systemd.time(7) calendar format.";
    };
  };

  config = {
    virtualisation.docker = {
      enable = true;
      logDriver = "local";
      daemon.settings = {
        metrics-addr = "127.0.0.1:9323";
        features.containerd-snapshotter = false;
        log-opts = {
          max-size = "20m";
          max-file = "2";
        };
      };
    };

    systemd = {
      services.docker-record-image-usage = {
        description = "Record when each Docker image is last used by a container";
        after = [ "docker.service" ];
        bindsTo = [ "docker.service" ];
        wantedBy = [ "multi-user.target" ];
        environment.IMAGE_USAGE_DIRECTORY = imageUsageDirectory;
        serviceConfig = {
          ExecStart = lib.getExe recordImageUsage;
          StateDirectory = baseNameOf imageUsageDirectory;
          Restart = "always";
          RestartSec = 5;
        };
      };

      services.docker-cleanup = {
        description = "Remove stopped containers, unused volumes and networks, and outdated images";
        after = [ "docker.service" ];
        requires = [ "docker.service" ];
        startAt = cfg.cleanupDates;
        environment = {
          IMAGE_USAGE_DIRECTORY = imageUsageDirectory;
          IMAGE_RETENTION_DAYS = toString cfg.imageRetentionDays;
        };
        serviceConfig = {
          Type = "oneshot";
          ExecStart = lib.getExe cleanup;
          StateDirectory = baseNameOf imageUsageDirectory;
        };
      };

      timers.docker-cleanup.timerConfig.Persistent = true;
    };
  };
}
