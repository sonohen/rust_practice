{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      system = "aarch64-darwin"; # M1/M2/M3 Macなら
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
    in {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          # pkgs.rust-bin.stable.latest.default
          # pkgs.rust-bin.nightly.latest.default  # nightlyはこっち
          pkgs.rust-bin.stable."1.95.0".default # バージョン固定はこっち
        ];
        
        shellHook = ''
          alias vim='vim'
        '';
      };
    };
}
