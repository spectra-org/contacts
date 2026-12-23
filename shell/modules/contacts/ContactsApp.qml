pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell.Io
import QtQuick
import "../windows"

// The contacts window: its own Quickshell process (`qs -p
// shell/contacts-app.qml`, AppLink); AppWindowState does
// open/close/toggle. IPC target `contactsapp` (also `quit`). Data only.
AppWindowState {
    id: root

    name: "contacts"
    shortcut: "contacts"
    description: "Toggle the contacts window"
    // The service's state carries `decorations` (the config's).
    conf: Contacts.info ?? ({})

    IpcHandler {
        target: root.ipcTarget

        function toggle(): void {
            root.toggle();
        }
        function open(): void {
            root.open();
        }
        function close(): void {
            root.close();
        }
        function quit(): void {
            root.quit();
        }
        // Open on one contact (`spectra-contacts app --contact <id>`, Mail's
        // Open in Contacts).
        function show(id: string): void {
            Contacts.reveal(id);
            root.open();
        }
    }
}
