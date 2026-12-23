{
    # The contacts app: service, CLI, app window; its home-manager and NixOS modules.
    # The docs site's page of this app (spectra-org.github.io, 147).
    flake.lib.docs.fragments.contacts = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-contacts = default;
    };
    flake.nixosModules = rec {
        default = {imports = [../nixos];};
        spectra-contacts = default;
    };
    perSystem = {
        config,
        inputs',
        pkgs,
        ...
    }: let
        kit = inputs'.kit.packages.spectra-qml-kit;
    in {
        checks.settings = import ../tests/settings.nix {
            inherit pkgs;
            home = {imports = [../home];};
            contacts = config.packages.spectra-contacts;
        };
        packages.spectra-contacts = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
            spectra-qml-kit = kit;
        };
    };
}
