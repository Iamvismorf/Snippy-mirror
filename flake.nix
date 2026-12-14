{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";
  };

  outputs = {
    self,
    nixpkgs,
    ...
  }: let
    forAllSystems = fn:
      nixpkgs.lib.genAttrs nixpkgs.lib.platforms.linux (
        system: fn system nixpkgs.legacyPackages.${system}
      );
  in {
    devShells = forAllSystems (_: pkgs: {
      default = import ./shell.nix {
        inherit pkgs;
      };
    });
  };
}
