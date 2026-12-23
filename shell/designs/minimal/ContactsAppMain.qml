import Quickshell
import QtQuick
import "../../core"
import "../../modules/contacts"
import "contacts"

// The contacts app process's design root: the window, made on the first
// open and kept while hidden. First makes sure it is the only app
// (ContactsApp.link.claim(): an older one is raised and this one quits).
Scope {
    id: root

    property bool mine: false
    property bool wasOpen: false

    Connections {
        target: ContactsApp.link
        function onClaimed() {
            root.mine = true;
        }
    }

    readonly property bool open: ContactsApp.openOn !== ""
    property bool made: false
    property string lastOn: ""

    LazyLoader {
        active: root.mine && root.made
        ContactsWindow {
            open: root.open
            screen: Quickshell.screens.find(s => s.name === root.lastOn) ?? Quickshell.screens[0]
        }
    }

    onOpenChanged: {
        if (open) {
            wasOpen = true;
            lastOn = ContactsApp.openOn;
            made = true;
        } else if (wasOpen && ContactsApp.closeMode === "quit")
            Qt.callLater(Qt.quit);
    }
    Component.onCompleted: {
        wasOpen = open;
        made = open;
        lastOn = ContactsApp.openOn;
        Contacts.probeAt("qml");
        ContactsLink.autoStart = true;
        ContactsApp.link.claim();
    }
}
