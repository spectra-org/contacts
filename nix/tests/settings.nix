# Contacts' typed settings written as contacts.toml and checked by its own binary, also with the
# shell on (whose `spectra config check` does not know contacts). Returns a derivation: building it
# is the test.
{
    pkgs,
    home,
    contacts,
}: let
    inherit (pkgs) lib;
    t = lib.types;
    any = lib.mkOption {
        type = t.attrsOf t.anything;
        default = {};
    };
    stubs = {
        options = {
            home.packages = lib.mkOption {
                type = t.listOf t.anything;
                default = [];
            };
            home.sessionVariables = any;
            xdg.configFile = any;
            xdg.mimeApps.defaultApplications = any;
            systemd.user.services = any;
            systemd.user.sessionVariables = any;
            warnings = lib.mkOption {
                type = t.listOf t.anything;
                default = [];
            };
            # The shell's module is not imported: only what the checker looks at, a binary that fails.
            programs.spectra.shell.enable = lib.mkOption {default = true;};
            programs.spectra.shell.package = lib.mkOption {
                default = pkgs.writeShellScriptBin "spectra" "echo the shell checked a contacts file >&2; exit 1";
            };
        };
    };
    cfg =
        (lib.evalModules {
            modules = [
                stubs
                home
                {_module.args.pkgs = pkgs;}
                {
                    programs.spectra.contacts = {
                        enable = true;
                        package = contacts;
                        settings.refresh_min = 30;
                    };
                }
            ];
        }).config;
    file = cfg.xdg.configFile."spectra/contacts.toml".source;
in
    pkgs.runCommand "contacts-settings-check" {nativeBuildInputs = [contacts];} ''
        grep -q 'refresh_min = 30' ${file}
        printf 'no_such_key = 1\n' > bad.toml
        if spectra-contacts config check bad.toml 2>/dev/null; then echo "a bad contacts.toml passed" >&2; exit 1; fi
        touch $out
    ''
