import Quickshell
import QtQuick
import "../../../modules/contacts"
import "../../../core"
import ".."

// The contacts window (the kit's AppWindow): CW1's three panes.
AppWindow {
    id: win

    title: "Spectra Contacts"
    mode: ContactsApp.windowMode
    memory: Paths.stateDir + "/contacts/window.json"
    decorations: ContactsApp.decorations
    escCloses: false
    preferred: Qt.size(Math.min(1200, (screen?.width ?? 1200) * 0.8), Math.min(760, (screen?.height ?? 760) * 0.8))
    minimum: Qt.size(720, 480)
    onCloseRequested: ContactsApp.close()

    Connections {
        target: ContactsApp

        function onWindowRaise() {
            win.hypr.raise();
        }
        function onWindowToggle() {
            if (win.hypr.focused || !win.hypr.found)
                ContactsApp.close();
            else
                win.hypr.raise();
        }
    }

    ContactsView {
        anchors.fill: parent
        focus: true
    }
}
