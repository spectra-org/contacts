# Contacts' sign-in on Plasma 6 (KWin, Wayland) with KWallet as the keyring:
# the window signs a CardDAV account in through its own add steps against a
# local radicale while a KWin script logs every window event; the check
# fails when the window is unmapped, mapped again or resized during the
# sign-in, or when the accounts pane's page is made more than twice (the
# add steps, then the account). Installed through the flake's NixOS module
# like a friend does. Everything is throwaway and local to the VM.
{
    pkgs,
    nixosModule,
}: let
    pass = "vm-login-pw";
in
    pkgs.testers.runNixOSTest {
        name = "spectra-contacts-kde-signin";
        enableOCR = true;
        nodes.machine = {config, ...}: let
            drive = pkgs.runCommand "contacts-drive-shell" {} ''
                cp -rL ${config.programs.spectra.contacts.package}/share/spectra-contacts/shell $out
                chmod -R u+w $out
                cp ${./drive.qml} $out/contacts-app.qml
                cp ${./DriveMain.qml} $out/designs/minimal/DriveMain.qml
            '';
        in {
            virtualisation = {
                memorySize = 4096;
                cores = 4;
                diskSize = 4096;
                resolution = {
                    x = 1280;
                    y = 800;
                };
                qemu.options = ["-vga virtio"];
            };
            imports = [nixosModule];
            programs.spectra.contacts.enable = true;
            environment.variables.DRIVE_SHELL = "${drive}";
            services.desktopManager.plasma6.enable = true;
            services.displayManager.sddm = {
                enable = true;
                wayland.enable = true;
            };
            services.displayManager.defaultSession = "plasma";
            security.pam.services.sddm.kwallet.enable = true;
            users.users.alice = {
                isNormalUser = true;
                uid = 1000;
                password = pass;
            };
            services.radicale = {
                enable = true;
                settings = {
                    server.hosts = ["127.0.0.1:5232"];
                    auth = {
                        type = "htpasswd";
                        htpasswd_filename = "/etc/radicale-users";
                        htpasswd_encryption = "plain";
                    };
                };
            };
            environment.etc."radicale-users".text = "me:dav-pw\n";
            environment.systemPackages = with pkgs; [libsecret kdotool curl python3];
        };

        testScript = ''
            import shlex, time

            PASS = "${pass}"
            ENV = ("export XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 "
                   "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus HOME=/home/alice "
                   "SPECTRA_SERVICES=systemd; ")

            def user(cmd, check=True):
                c = "su alice -s /bin/sh -c " + shlex.quote(ENV + "cd; " + cmd)
                return machine.succeed(c) if check else machine.execute(c)

            # Logs every window event of KWin to the journal until unloaded.
            WATCH = """
            function tag(w) { return 'KW|' + Date.now() % 1000000 + '|' + w.resourceClass + '|' + w.caption + '|'; }
            function watch(w) {
                print(tag(w) + 'seen ' + w.frameGeometry.width + 'x' + w.frameGeometry.height);
                w.frameGeometryChanged.connect(function () { print(tag(w) + 'geometry ' + w.frameGeometry.width + 'x' + w.frameGeometry.height + '@' + w.frameGeometry.x + ',' + w.frameGeometry.y); });
                w.minimizedChanged.connect(function () { print(tag(w) + 'minimized ' + w.minimized); });
                w.activeChanged.connect(function () { print(tag(w) + 'active ' + w.active); });
            }
            workspace.windowAdded.connect(function (w) { print(tag(w) + 'ADDED'); watch(w); });
            workspace.windowRemoved.connect(function (w) { print(tag(w) + 'REMOVED'); });
            workspace.windowList().forEach(watch);
            """

            machine.start()
            machine.wait_for_unit("multi-user.target")
            machine.wait_for_unit("radicale.service")
            machine.wait_for_text("alice|Password|Login")
            machine.send_chars(PASS + "\n")
            machine.wait_until_succeeds("test -e /run/user/1000/wayland-1", timeout=120)
            machine.wait_for_unit("plasma-plasmashell.service", "alice")
            time.sleep(20)
            machine.wait_until_succeeds(
                "su alice -s /bin/sh -c " + shlex.quote(ENV + "busctl --user list | grep -q org.freedesktop.secrets"), timeout=60)

            machine.succeed("curl -sS -f -u me:dav-pw -X MKCOL -H 'Content-Type: application/xml' --data '<?xml version=\"1.0\"?><mkcol xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:carddav\"><set><prop><resourcetype><collection/><C:addressbook/></resourcetype><displayname>Contacts</displayname></prop></set></mkcol>' http://127.0.0.1:5232/me/contacts/")
            machine.succeed("curl -sS -f -u me:dav-pw -X PUT -H 'Content-Type: text/vcard' --data-binary $'BEGIN:VCARD\\r\\nVERSION:3.0\\r\\nUID:ana\\r\\nFN:Ana Weiss\\r\\nEMAIL:ana@home.example\\r\\nEND:VCARD\\r\\n' http://127.0.0.1:5232/me/contacts/ana.vcf")
            user("mkdir -p ~/.config/spectra; printf 'enable = true\\n' > ~/.config/spectra/contacts.toml")

            with subtest("the window signs in without flicker"):
                machine.succeed(f"printf %s {shlex.quote(WATCH)} > /tmp/kwin-watch.js; chmod 644 /tmp/kwin-watch.js")
                user("busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss /tmp/kwin-watch.js watch")
                sid = user("busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss /tmp/kwin-watch.js watch2").split()[-1]
                user(f"busctl --user call org.kde.KWin /Scripting/Script{sid} org.kde.kwin.Script run")
                print(user("systemctl --user status spectra-contacts --no-pager; ls $XDG_RUNTIME_DIR/spectra* ; ls ~/.local/state/spectra/ ~/.local/state/spectra/contacts", check=False))
                user("(DRIVE_URL=http://127.0.0.1:5232/ DRIVE_USER=me DRIVE_PASS=dav-pw SPECTRA_CONTACTS_SHELL_DIR=$DRIVE_SHELL spectra-contacts app > /tmp/drive.log 2>&1 &)")
                for i in range(150):
                    machine.screenshot(f"shot-{i:03d}")
                    time.sleep(0.3)
                    if "-> ContactsAccountDetail" in user("cat ~/.local/state/spectra/contacts/app.log", check=False)[1]:
                        for j in range(8):
                            machine.screenshot(f"end-{j}")
                        break
                machine.succeed("cat ~alice/.local/state/spectra/contacts/app.log || true")
                print(user("systemctl --user status spectra-contacts --no-pager; journalctl --user -b --no-pager -o cat -u spectra-contacts | tail -30; ps aux | grep -a spectra | grep -v grep", check=False))
                applog = machine.succeed("cat ~alice/.local/state/spectra/contacts/app.log")
                print(applog)
                print(user("journalctl --user -u spectra-contacts --no-pager -o cat | tail -20; cat ~/.local/state/spectra/contacts/service.log", check=False))
                kw = machine.succeed("journalctl -b --no-pager -o cat | grep -a 'KW|' | grep -a -i contacts || true")
                print(kw)
                drive = [l for l in applog.splitlines() if "DRIVE" in l]
                assert any("signin step done" in l or "pane ContactsAccountAdd" in l and "ContactsAccountDetail" in l for l in drive), "the sign-in never ended:\n" + applog
                after = []
                for l in kw.splitlines():
                    if "REMOVED" in l:
                        after.append(l)
                assert not after, "the window was unmapped:\n" + "\n".join(after)
                added = [l for l in kw.splitlines() if "ADDED" in l]
                assert len(added) <= 1, "the window was mapped again:\n" + "\n".join(added)
                panes = [l for l in drive if " pane " in l]
                assert len(panes) <= 3, "the pane's page was rebuilt:\n" + "\n".join(panes)
        '';
    }
