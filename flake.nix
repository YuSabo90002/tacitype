{
  description = "tacitype — offline simulator for engine-led implicit commit Japanese input";

  # nixpkgs is pinned through flake.lock (rustc 1.95 at this rev; >= 1.88 is required
  # for sweet-ime's edition 2024 let-chains, so rust-overlay is not needed).
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            rustc
            cargo
            clippy
            rustfmt
            curl
            git
            unzip
            coreutils
            cacert
            jq
            bzip2
          ];
          shellHook = ''
            _tacitype_rv="$(rustc --version | awk '{print $2}')"
            if [ "$(printf '%s\n%s\n' 1.88.0 "$_tacitype_rv" | sort -V | head -n1)" != "1.88.0" ]; then
              echo "tacitype: rustc $_tacitype_rv is older than 1.88.0 (needed for edition 2024 let-chains)" >&2
              exit 1
            fi
            unset _tacitype_rv
          '';
        };
      });
    };
}
