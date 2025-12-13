{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  env.DATABASE_URL = "postgresql://user:pass@localhost:5432/komik";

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
        user = "user";
        pass = "pass";
      }
    ];
  };

  git-hooks.hooks = {
    clippy.enable = true;
    nixpkgs-fmt.enable = true;
    machete = {
      enable = true;
      name = "Check unused dependencies";
      entry = "cargo machete --fix";
    };
    sort = {
      enable = true;
      name = "Sort dependencies";
      entry = "cargo sort --workspace --grouped";
    };
  };
}
