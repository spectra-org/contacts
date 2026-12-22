pkgs:
with pkgs; [
    socat
    dbus
    xvfb
    coreutils
    # tools/fake-carddav: a local CardDAV server for live checks
    radicale
    curl
]
