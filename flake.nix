{
  description = "Logos logoscore TUI - Rust terminal UI for managing a logoscore daemon";

  inputs = {
    logos-nix.url = "github:logos-co/logos-nix";
    nixpkgs.follows = "logos-nix/nixpkgs";
    logos-logoscore-cli.url = "github:logos-co/logos-logoscore-cli";
  };

  outputs = { self, nixpkgs, logos-nix, logos-logoscore-cli }:
    let
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f {
        inherit system;
        pkgs = import nixpkgs { inherit system; };
        logoscoreCli = logos-logoscore-cli.packages.${system}.cli;
      });
    in
    {
      packages = forAllSystems ({ pkgs, system, logoscoreCli }:
        let
          pname = "logoscore-tui";
          version = "0.1.0";

          tui = pkgs.rustPlatform.buildRustPackage {
            inherit pname version;
            src = ./.;

            # Vendor crates from the Cargo.lock via importCargoLock, which fetches
            # from static.crates.io (the CDN). The default fetchCargoVendor path
            # (cargoHash) hits crates.io/api/v1/.../download, which now returns
            # intermittent 403s under the API rate limit. See:
            # https://github.com/rust-lang/crates.io/issues/13482
            cargoLock.lockFile = ./Cargo.lock;

            meta = with pkgs.lib; {
              description = "Rust TUI for managing a logoscore daemon";
              platforms = platforms.unix;
              mainProgram = "logoscore-tui";
            };
          };

          wrapped = pkgs.stdenvNoCC.mkDerivation {
            pname = "${pname}-wrapped";
            inherit version;
            dontUnpack = true;

            installPhase = ''
              runHook preInstall
              mkdir -p $out/bin

              cp -L ${tui}/bin/logoscore-tui $out/bin/.logoscore-tui-unwrapped
              cp -L ${logoscoreCli}/bin/logoscore $out/bin/logoscore

              cat > $out/bin/logoscore-tui <<EOF
#!/bin/sh
export LOGOSCORE_BIN="\''${LOGOSCORE_BIN:-$out/bin/logoscore}"
exec "$out/bin/.logoscore-tui-unwrapped" "\$@"
EOF
              chmod +x $out/bin/logoscore-tui

              runHook postInstall
            '';

            meta = with pkgs.lib; {
              description = "Rust TUI for managing a logoscore daemon (with bundled logoscore)";
              platforms = platforms.unix;
              mainProgram = "logoscore-tui";
            };
          };
        in
        {
          logoscore-tui = wrapped;
          logoscore-tui-unwrapped = tui;
          default = wrapped;
        }
      );

      checks = forAllSystems ({ pkgs, system, ... }:
        let
          tui = self.packages.${system}.logoscore-tui-unwrapped;
        in {
          tests = pkgs.rustPlatform.buildRustPackage {
            pname = "logoscore-tui-tests";
            version = "0.1.0";
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            doCheck = true;
            meta.platforms = pkgs.lib.platforms.unix;
          };
        }
      );

      devShells = forAllSystems ({ pkgs, logoscoreCli, ... }: {
        default = pkgs.mkShell {
          nativeBuildInputs = [
            pkgs.rustc
            pkgs.cargo
            pkgs.rustfmt
            pkgs.clippy
          ];
          shellHook = ''
            export LOGOSCORE_BIN="${logoscoreCli}/bin/logoscore"
            echo "logoscore-tui development environment"
            echo "LOGOSCORE_BIN: $LOGOSCORE_BIN"
          '';
        };
      });
    };
}
