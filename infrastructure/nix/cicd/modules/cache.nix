{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.app.runner.cache;

  cleanup = pkgs.writeShellApplication {
    name = "ci-cache-cleanup";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.findutils
      pkgs.gawk
    ];
    text = builtins.readFile ./cache-cleanup.sh;
  };
in
{
  options.app.runner.cache = {
    directory = lib.mkOption {
      type = lib.types.str;
      default = "/var/cache/ci";
      description = "Host directory holding the job caches, one subdirectory per CI provider.";
    };

    maxAgeDays = lib.mkOption {
      type = lib.types.ints.positive;
      default = 14;
      description = "Days a cache file can stay unread before the cleanup removes it.";
    };

    maxSizeGiB = lib.mkOption {
      type = lib.types.ints.positive;
      default = 50;
      description = "Size the cache directory is brought back under, oldest read files first.";
    };

    cleanupDates = lib.mkOption {
      type = lib.types.str;
      default = "hourly";
      description = "When the cleanup runs, in the systemd.time(7) calendar format.";
    };
  };

  config = {
    systemd = {
      tmpfiles.rules = [ "d ${cfg.directory} 0755 root root -" ];

      services.ci-cache-cleanup = {
        description = "Remove old CI cache files and keep the cache under its size limit";
        startAt = cfg.cleanupDates;
        environment = {
          CACHE_DIRECTORY = cfg.directory;
          CACHE_MAX_AGE_DAYS = toString cfg.maxAgeDays;
          CACHE_MAX_SIZE_GIB = toString cfg.maxSizeGiB;
        };
        serviceConfig = {
          Type = "oneshot";
          ExecStart = lib.getExe cleanup;
          Nice = 19;
          IOSchedulingClass = "idle";
        };
      };

      timers.ci-cache-cleanup.timerConfig.Persistent = true;
    };
  };
}
