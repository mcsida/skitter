{
  description = "Skitter development flake";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in
      {
        devShells.default =
          with pkgs;
          mkShell {
            buildInputs = [
              appstream
              blueprint-compiler
              desktop-file-utils
              flatpak
              flatpak-builder
              gcc
              glib
              gnome-builder
              gtk4
              libadwaita
              meson
              ninja
              pkg-config
              rust-bin.stable.latest.default
            ];
          };
      }
    );
}
