# programs.spectra.contacts on NixOS without home-manager: the package (its
# desktop entry) and the user unit for every user. Config files stay per user.
{
    config,
    lib,
    pkgs,
    ...
}: let
    cfg = config.programs.spectra.contacts;
in {
    key = "spectra/nixos/contacts";
    options.programs.spectra.contacts = {
        enable = lib.mkEnableOption "the contacts app: spectra-contacts (service, CLI, window)";
        package = lib.mkOption {
            type = lib.types.package;
            default = pkgs.callPackage ../package.nix {};
            defaultText = lib.literalExpression "pkgs.callPackage <contacts>/nix/package.nix { }";
            description = "The spectra-contacts package.";
        };
    };
    config = lib.mkIf cfg.enable {
        environment.systemPackages = [cfg.package];
        systemd.user.services.spectra-contacts = {
            description = "Spectra contacts service (CardDAV sync)";
            after = ["graphical-session.target"];
            partOf = ["graphical-session.target"];
            # The session's programs (xdg-open's handlers, protonmail-bridge), not only the unit's few.
            path = ["/etc/profiles/per-user/%u" "/run/current-system/sw"];
            environment.SPECTRA_SERVICES = "systemd";
            serviceConfig = {
                Type = "exec";
                ExecStart = "${cfg.package}/bin/spectra-contacts serve";
                Restart = "on-failure";
                RestartSec = "5s";
            };
        };
        # The CLI and the window start the unit instead of a second service.
        environment.sessionVariables.SPECTRA_SERVICES = "systemd";
    };
}
