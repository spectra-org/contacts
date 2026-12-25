import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// Rename or delete a group (its people stay); delete asks for a second press.
Row {
    id: root

    readonly property var g: Contacts.group ?? ({})
    property bool deleting: false
    property string error: ""

    function done(m: var, next: string): void {
        if (m.ok)
            Contacts.show(next);
        else
            error = "Not changed (" + (m.error ?? "error") + ").";
    }
    function rename(): void {
        const to = name.text.trim();
        if (to === "" || to === g.name)
            return;
        // A Nextcloud group is its name; a group card keeps its id.
        const id = g.source === "categories" ? "cat:" + g.book + ":" + to : g.id;
        Contacts.request("save_group", {
            id: g.id,
            book: null,
            name: to,
            members: g.members
        }, m => root.done(m, "group:" + id));
    }

    spacing: Look.space.sm
    onGChanged: deleting = false

    Field {
        id: name
        width: 220
        height: Look.control.md
        text: root.g.name ?? ""
        onAccepted: root.rename()
    }
    Button {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: "tonal"
        text: "Rename"
        enabled: name.text.trim() !== "" && name.text.trim() !== root.g.name
        onClicked: root.rename()
    }
    Button {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: "tonal"
        icon: "delete"
        text: root.deleting ? "Press again to delete" : "Delete group"
        onClicked: {
            if (!root.deleting)
                root.deleting = true;
            else
                Contacts.request("delete_group", {
                    id: root.g.id
                }, m => root.done(m, "all"));
        }
    }
    Label {
        anchors.verticalCenter: parent.verticalCenter
        role: "label"
        color: Theme.error
        text: root.error
    }
}
