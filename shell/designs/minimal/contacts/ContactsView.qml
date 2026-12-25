pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."
import "accounts"

// CW1: the sidebar (books, groups, Accounts), the list, the detail (a
// contact, a group, or the editor). Accounts takes the list's and the
// detail's place. Keys: n new, e edit, / search, Esc back.
//   page:     "", "accounts" or "duplicates" (C6); editing: the editor is open (`editId`:
//             the contact, "" a new one)
FocusScope {
    id: root

    property string page: ""
    property bool editing: false
    property string editId: ""
    readonly property alias accountsPage: accounts.item
    readonly property var editor: editing ? pane.item : null
    // The strip above the detail for the window's own buttons (none without them).
    readonly property real barHeight: controls.shown ? Look.control.md + 2 * Look.space.sm : 0

    Component.onCompleted: Contacts.probeAt("view")

    function newContact(): void {
        page = "";
        editing = false;
        editId = "";
        editing = true;
    }
    function edit(): void {
        if (Contacts.contact?.writable) {
            editing = false;
            editId = Contacts.contact.id;
            editing = true;
        }
    }

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Escape && ContactsMerge.ids.length > 0) {
            ContactsMerge.close();
            e.accepted = true;
        } else if (e.key === Qt.Key_Escape && (editing || page !== "")) {
            editing = false;
            page = "";
            e.accepted = true;
        } else if (!editing && page === "" && e.text === "n" && !Contacts.hidden) {
            newContact();
            e.accepted = true;
        } else if (!editing && page === "" && e.text === "e") {
            edit();
            e.accepted = true;
        } else if (!editing && page === "" && e.text === "/") {
            list.search();
            e.accepted = true;
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.surface
    }

    // The empty strip moves the window when the desktop draws no title bar.
    WindowDragArea {
        width: root.width
        height: Look.control.md + 2 * Look.space.sm
    }

    ContactsSidebar {
        id: side
        host: root
        height: parent.height
    }

    ContactsList {
        id: list
        visible: root.page === ""
        x: side.width
        width: Math.min(360, (root.width - side.width) * 0.42)
        height: parent.height
    }

    Item {
        visible: root.page === ""
        x: list.x + list.width
        width: root.width - x
        height: parent.height

        Rectangle {
            width: 1
            height: parent.height
            color: Theme.outlineVariant
        }
        Loader {
            id: pane
            anchors.fill: parent
            anchors.topMargin: root.barHeight
            sourceComponent: root.editing ? editor : Contacts.contact ? person : Contacts.group ? groupView : empty
        }
    }

    Loader {
        id: accounts
        active: root.page === "accounts"
        x: side.width
        y: root.barHeight
        width: root.width - side.width
        height: parent.height - root.barHeight
        sourceComponent: ContactsAccountsPage {}
    }

    Loader {
        id: duplicates
        active: root.page === "duplicates"
        x: side.width
        y: root.barHeight
        width: root.width - side.width
        height: parent.height - root.barHeight
        sourceComponent: ContactsDuplicates {}
    }

    ContactsMergeToast {
        x: side.width + (root.width - side.width - width) / 2
        y: root.height - height - Look.space.xl
    }

    Loader {
        anchors.fill: parent
        active: ContactsMerge.ids.length > 0
        sourceComponent: ContactsMergeDialog {}
    }

    // The window's own minimize, maximize and close.
    Item {
        x: root.width - Look.space.md - controls.width
        y: Look.space.sm
        width: controls.width
        height: Look.control.md
        WindowControls {
            id: controls
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Component {
        id: person
        ContactsDetail {
            onEdit: root.edit()
        }
    }
    Component {
        id: groupView
        ContactsGroupDetail {}
    }
    Component {
        id: editor
        ContactsEditor {
            contactId: root.editId
            onDone: root.editing = false
        }
    }
    Component {
        id: empty
        Item {
            Label {
                anchors.centerIn: parent
                role: "body"
                color: Theme.onSurfaceVariant
                text: !Contacts.connected ? "Starting contacts…" : (Contacts.info.accounts ?? []).length === 0 ? "No account yet: add one under Accounts" : "Pick someone on the left"
            }
        }
    }
}
