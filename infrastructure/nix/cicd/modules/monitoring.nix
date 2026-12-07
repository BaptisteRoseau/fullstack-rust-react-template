{ config, lib, ... }:

let
  alloyConfigs = ../../../configs/alloy;
in
{
  config = {
    services.alloy = {
      enable = true;
      environmentFile = "/var/lib/secrets/alloy.env";
      extraFlags = [
        "--server.http.listen-addr=127.0.0.1:12345"
        "--disable-reporting"
      ];
    };

    environment.etc = lib.listToAttrs (
      map (name: lib.nameValuePair "alloy/${name}.alloy" { source = alloyConfigs + "/${name}.alloy"; }) [
        "outputs"
        "host"
        "journal"
        "docker"
      ]
    );

    systemd.services.alloy = {
      after = [ "docker.service" ];

      environment.NODE_NAME = config.networking.hostName;

      serviceConfig = {
        SupplementaryGroups = [ "docker" ];
        AmbientCapabilities = [ "CAP_DAC_READ_SEARCH" ];
        CapabilityBoundingSet = [ "CAP_DAC_READ_SEARCH" ];
      };
    };
  };
}
