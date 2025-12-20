{
  pkgs,
}:
{
  default = {
    name = "backend";

    env.RUST_BACKTRACE = "1";
    env.JEMALLOC_OVERRIDE = "${pkgs.jemalloc}/lib/libjemalloc.so";
    env.DATABASE_URL = "postgresql://partridge:130703@localhost:5432/komik";

    packages = with pkgs; [
      rust-bin.stable.latest.default
      jemalloc
      cargo-sort
      (diesel-cli.override {
        sqliteSupport = false;
        mysqlSupport = false;
        postgresqlSupport = true;
      })
    ];

    process.managers = {
      process-compose = {
        tui.enable = false;
      };
    };

    services = {
      postgres = {
        enable = true;
        package = pkgs.postgresql_18;
        listen_addresses = "127.0.0.1";
        initialDatabases = [
          {
            name = "komik";
            user = "partridge";
            pass = "130703";
          }
        ];
      };
    };

    git-hooks.hooks = {
      clippy = {
        enable = true;
        name = "cargo-clippy";
        settings.allFeatures = true;
        packageOverrides = {
          cargo = pkgs.rust-bin.stable.latest.default;
          clippy = pkgs.rust-bin.stable.latest.default;
        };
      };
      machete = {
        enable = true;
        name = "cargo-machete";
        package = pkgs.cargo-machete;
        entry = "cargo machete --fix";
      };
    };
  };
}
