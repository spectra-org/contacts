//@ pragma UseQApplication
// The VM check's entry (kde-signin.nix): the contacts window, as the app
// makes it, plus a script that signs a CardDAV account in through the
// window's own add steps and logs every change of the page and of the
// window. Copied next to contacts-app.qml; not part of the package.
//@ pragma Env QT_QPA_PLATFORMTHEME=gtk3
//@ pragma Env SPECTRA_CONTACTS_APP=1
//@ pragma AppId spectra-contacts
//@ pragma ShellId spectra-contacts
import Quickshell
import QtQuick

ShellRoot {
    LazyLoader {
        active: true
        source: "designs/minimal/DriveMain.qml"
    }
}
