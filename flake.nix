{
    description = "Spectra Contacts: CardDAV address books and groups on the desktop (with or without the Spectra shell)";

    inputs = {
        nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
        flake-parts = {
            url = "github:hercules-ci/flake-parts";
            inputs.nixpkgs-lib.follows = "nixpkgs";
        };
        import-tree.url = "github:vic/import-tree";
        treefmt-nix = {
            url = "github:numtide/treefmt-nix";
            inputs.nixpkgs.follows = "nixpkgs";
        };
    };

    # One flake-parts module per concern under nix/flake/. Only the decisions
    # and mockups exist so far: the packages, the kit input (crane, hooks,
    # checks) come with the first code, as in calendar.
    outputs = inputs: inputs.flake-parts.lib.mkFlake {inherit inputs;} (inputs.import-tree ./nix/flake);
}
