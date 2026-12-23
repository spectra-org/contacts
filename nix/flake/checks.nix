{
    inputs,
    self,
    ...
}: {
    # clippy and the tests in the sandbox, every package builds (`nix flake
    # check` alone only evaluates them), and the kit's tree checks on this repo
    # (qmldir, scroll views, sizes, imports, cross-repo pins; tools/arch-allow.txt).
    # This repo's own checks: the other files here.
    perSystem = {
        config,
        inputs',
        lib,
        pkgs,
        ...
    }: let
        lint =
            if inputs ? kit
            then inputs'.kit.packages.spectra-lint
            else config.packages.spectra-lint;
    in {
        checks =
            {
                workspace-clippy = config.packages.spectra-workspace.clippy;
                workspace-tests = config.packages.spectra-workspace.tests;
                # Plasma 6 with KWallet as the keyring: the window's sign-in on KWin (needs KVM).
                vm-kde-signin = import ../vm/kde-signin.nix {
                    inherit pkgs;
                    nixosModule = self.nixosModules.default;
                };
                lint = pkgs.runCommand "spectra-lint-check" {} ''
                    ${lint}/bin/spectra-lint ${../..}
                    touch $out
                '';
            }
            // lib.mapAttrs' (n: lib.nameValuePair "package-${n}") config.packages;
    };
}
