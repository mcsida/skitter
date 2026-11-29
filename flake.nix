{
  description = "Skitter development flake";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };
        name = "skitter";
        appid = "at.mcsida.skitter";
      in
      {
        packages.default = with pkgs; {
          buildInputs = with pkgs; [
            appstream
            blueprint-compiler
            desktop-file-utils
            flatpak
            flatpak-builder
            glib
            gtk4
            libadwaita
          ];
          nativeBuildInputs = with pkgs; [
            blueprint-compiler
            cargo
            clippy
            gcc
            gdb
            meson
            ninja
            pkg-config
            rustc
            rustfmt
          ];
          src =
            let
              fs = lib.fileset;
            in
            fs.toSource {
              root = ./.;
              fileset = fs.difference ./. (
                fs.unions [
                  (fs.maybeMissing ./result)
                  (fs.maybeMissing ./build)
                  ./flake.nix
                  ./flake.lock
                ]
              );
            };
        };
        devShells.default =
          let
            build = pkgs.writeShellScriptBin "build" ''
              meson setup -Dprofile=development build
            '';
            run = pkgs.writeShellScriptBin "run" ''
              meson compile -C build && ./build/cargo-target/debug/${name}
            '';
          in
          with pkgs;
          mkShell {
            src = ./.;
            buildInputs = self.packages.${system}.default.buildInputs;
            nativeBuildInputs = self.packages.${system}.default.nativeBuildInputs ++ [
              build
              run
            ];
            GSETTINGS_SCHEMA_DIR = "${pkgs.gtk4}/share/gsettings-schemas/${pkgs.gtk4.name}/glib-2.0/schemas/:${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}/glib-2.0/schemas/:./build/data/";
          };
      }
    );
}
