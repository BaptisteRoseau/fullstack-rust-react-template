{ ... }:

{
  imports = [
    ./hardware-configuration.nix
    ./disko.nix
    ../../modules/gitlab-runner.nix
  ];

  app.runner = {
    gitlab.concurrentJobs = 2;
    cache.maxSizeGiB = 50;
  };

  system.stateVersion = "25.11";
}
