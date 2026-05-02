{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }@inputs:
    let
      system = "aarch64-darwin"; # M1/M2/M3 Macなら
      pkgs = import inputs.nixpkgs {
        inherit system;
        overlays = [ inputs.rust-overlay.overlays.default ];
      };
    in {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          # pkgs.rust-bin.stable.latest.default
          # pkgs.rust-bin.nightly.latest.default  # nightlyはこっち
          (pkgs.rust-bin.stable."1.95.0".default.override {
            extensions = [ "rust-src" "rust-analyzer" ];
          }) # バージョン固定はこっち
        ];
        
        shellHook = ''
          alias vim='vim'
        '';
      };
    };
}
