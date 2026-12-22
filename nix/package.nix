# spectra-contacts: the contacts service, its CLI and the contacts window.
{
    lib,
    stdenvNoCC,
    makeWrapper,
    makeDesktopItem,
    copyDesktopItems,
    quickshell,
    xdg-utils,
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
    spectra-qml-kit ? callPackage ((import ./sources.nix).kit + "/qml/nix/package.nix") {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-contacts";
    version = (lib.importTOML ../crates/contacts-service/Cargo.toml).package.version;

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [
            # Without the home-manager module: no build reads it.
            (lib.fileset.difference ./.. ./home)
        ];
    };

    nativeBuildInputs = [makeWrapper copyDesktopItems];
    dontWrapQtApps = true;

    desktopItems = [
        (makeDesktopItem {
            name = "spectra-contacts";
            desktopName = "Spectra Contacts";
            genericName = "Contacts";
            comment = "Your CardDAV / Nextcloud address books";
            exec = "spectra-contacts app";
            icon = "spectra-contacts";
            categories = ["Office" "ContactManagement"];
            startupWMClass = "spectra-contacts"; # the app's app id
        })
    ];

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-contacts $out/bin/spectra-contacts
        mkdir -p $out/share/spectra-contacts
        # The app and the kit it links to (core, blocks, motion, Look, …, fonts) as files.
        ${spectra-qml-kit.linkIn} shell
        cp -rL shell $out/share/spectra-contacts/shell
        chmod -R u+w $out/share/spectra-contacts/shell
        install -Dm644 nix/spectra-contacts.svg $out/share/icons/hicolor/scalable/apps/spectra-contacts.svg
        wrapProgram $out/bin/spectra-contacts \
          --set-default SPECTRA_QS ${quickshell}/bin/qs \
          --set-default SPECTRA_CONTACTS $out/bin/spectra-contacts \
          --set-default SPECTRA_CONTACTS_SHELL_DIR $out/share/spectra-contacts/shell \
          --prefix PATH : ${lib.makeBinPath [xdg-utils]}
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Contacts: CardDAV address books, a contacts window and the service for the Spectra shell";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-contacts";
    };
}
