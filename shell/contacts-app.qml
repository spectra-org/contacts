//@ pragma UseQApplication
// The contacts app: `qs -p shell/contacts-app.qml`. Its own
// Quickshell process: a shell restart or crash never closes it, and it needs
// no Spectra: it talks to the contacts service and starts it when none
// answers. The shared kit comes from the QML kit (spectra-org/kit/qml) through the links in
// this directory. The app id is the Hyprland class (matches
// spectra-contacts.desktop); SPECTRA_CONTACTS_APP tells the contacts module
// it is the app.
//@ pragma Env QT_QPA_PLATFORMTHEME=gtk3
//@ pragma Env SPECTRA_CONTACTS_APP=1
//@ pragma AppId spectra-contacts
//@ pragma ShellId spectra-contacts
import Quickshell
import QtQuick

ShellRoot {
    LazyLoader {
        active: true
        source: "designs/" + (Quickshell.env("SPECTRA_DESIGN") || "minimal") + "/ContactsAppMain.qml"
    }
}
