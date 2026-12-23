{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = {self, nixpkgs, rust-overlay}:
  let
    pkgs = import nixpkgs {
        system = "x86_64-linux";
        overlays = [ (import rust-overlay) ];
    };
  in
  {
    devShells.x86_64-linux.default = pkgs.mkShell {
      packages = [ 
        pkgs.rust-bin.stable.latest.default
        pkgs.rust-analyzer
      ];
    };
  };
}