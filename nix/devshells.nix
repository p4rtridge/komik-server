{
  pkgs,
}:
let
  username = "partridge";
  password = "12345678";
in
{
  default = {
    name = "backend";

    env.RUST_BACKTRACE = "1";
    env.JEMALLOC_OVERRIDE = "${pkgs.jemalloc}/lib/libjemalloc.so";
    env.DATABASE_URL = "postgresql://${username}:${password}@localhost:5432/komik";

    packages = with pkgs; [
      jemalloc
      rust-bin.stable.latest.default
      cargo-sort
      (diesel-cli.override {
        sqliteSupport = false;
        mysqlSupport = false;
        postgresqlSupport = true;
      })
    ];

    process.managers = {
      process-compose = {
        tui.enable = true;
      };
    };

    files = {
      ".devenv/mailpit-auth.txt".text = ''
        ${username}:${password}
      '';
    };

    services = {
      postgres = {
        enable = true;
        package = pkgs.postgresql_18;
        listen_addresses = "127.0.0.1";
        initialDatabases = [
          {
            name = "komik";
            user = username;
            pass = password;
          }
        ];
      };

      mailpit = {
        enable = true;
        smtpListenAddress = "127.0.0.1:1587";
        additionalArgs = [
          "--smtp-require-starttls"
          "--smtp-tls-cert"
          "sans:localhost"
          "--smtp-tls-key"
          "sans:localhost"
          "--smtp-auth-file"
          ".devenv/mailpit-auth.txt"
        ];
      };
    };

    git-hooks.hooks = {
      clippy = {
        enable = true;
        name = "cargo-clippy";
        settings.allFeatures = true;
        packageOverrides = let
          overridePkg = pkgs.rust-bin.stable.latest.default;
        in {
          cargo = overridePkg;
          clippy = overridePkg;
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
