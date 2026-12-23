# programs.spectra.contacts: the contacts app, with or without the shell.
# The key makes it one module however many copies are imported (Mail brings one, M21 there).
{
    key = "spectra/home/contacts";
    imports = [
        (import ((import ../sources.nix).kit + "/nix/modules/lib/app.nix") {
            name = "contacts";
            file = "contacts.toml";
            package = ../package.nix;
            options = ../options/generated/contacts.nix;
            what = ''
                the contacts app: spectra-contacts (service and CLI); its window
                opens on Add account until one is added in the app'';
            check = cfg: "${cfg.package}/bin/spectra-contacts config check";
            unit = cfg: {
                description = "Spectra contacts service (CardDAV sync)";
                exec = "${cfg.package}/bin/spectra-contacts serve";
            };
        })
    ];
}
