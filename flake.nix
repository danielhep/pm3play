{
  description = "PM3 Rust application with Slint GUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

        # Rust toolchain for local development
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # Rust toolchain
            rustup
            cargo-cross

            # Slint LSP
            slint-lsp

            # Build essentials
            pkg-config
            fontconfig
            freetype

            # For bindgen (needed by slint-backend-linuxfb)
            llvmPackages.libclang
            llvmPackages.clang
          ];

          shellHook = ''
            export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
            export LD_LIBRARY_PATH=${
              pkgs.lib.makeLibraryPath [
                pkgs.fontconfig
                pkgs.freetype
              ]
            }
            echo "PM3 Development Environment"
            echo "============================"
            echo "Build for PM3: ./build.sh"
          '';
        };
      }
    );
}
