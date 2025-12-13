{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  env.PRE_COMMIT_ALLOW_NO_CONFIG = "1";
  env.DATABASE_URL = "postgresql://partridge:130703@localhost:5432/komik";

  packages = with pkgs; [
    diesel-cli
    cargo-sort
    cargo-machete
  ];

  services.postgres = {
    enable = true;
    package = pkgs.postgresql_18;
    listen_addresses = "0.0.0.0";
    initialDatabases = [
      {
        name = "komik";
        user = "partridge";
        pass = "130703";
      }
    ];
  };
}
