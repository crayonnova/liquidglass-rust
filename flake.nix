# Dev shell for the liquidglass egui PoC: Linux native, Windows (cross) and web.
#   nix develop
#   cargo run --release                                          # Linux
#   cargo build --release --target x86_64-pc-windows-gnu         # Windows .exe
#   trunk serve --release                                        # web, http://127.0.0.1:8080
{
  description = "liquidglass-rust: Liquid Glass circle in egui (PoC)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # nixpkgs' rustc ships host std only; the overlay adds wasm + windows std.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      forAll = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
      ];
    in
    {
      devShells = forAll (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          rust = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
            targets = [
              "wasm32-unknown-unknown"
              "x86_64-pc-windows-gnu"
            ];
          };
          mingw = pkgs.pkgsCross.mingwW64;
          # winit/glutin dlopen these at runtime.
          runtimeLibs = with pkgs; [
            libGL
            libxkbcommon
            wayland
            libx11
            libxcursor
            libxi
            libxrandr
          ];
          libPath = pkgs.lib.makeLibraryPath runtimeLibs;
          host = pkgs.stdenv.hostPlatform.rust.cargoEnvVarTarget;
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              pkgs.trunk
              # Must equal the `wasm-bindgen` crate version pinned in Cargo.toml.
              pkgs.wasm-bindgen-cli
              pkgs.binaryen # wasm-opt; version pinned in Trunk.toml
              pkgs.wine64 # run the .exe locally: wine target/x86_64-pc-windows-gnu/release/liquidglass.exe
            ];
            TRUNK_OFFLINE = "true";
            LD_LIBRARY_PATH = libPath;
            # Host target only: bake runtime libs into RUNPATH so the binary runs outside this shell.
            "CARGO_TARGET_${host}_RUSTFLAGS" = "-C link-arg=-Wl,-rpath,${libPath}";
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc}/bin/x86_64-w64-mingw32-cc";
            # Full paths, not packages: a cross cc in packages would set CC for host builds too.
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib -C dlltool=${mingw.stdenv.cc.bintools}/bin/x86_64-w64-mingw32-dlltool";
          };
        }
      );

      formatter = forAll (system: nixpkgs.legacyPackages.${system}.nixfmt-rfc-style);
    };
}
