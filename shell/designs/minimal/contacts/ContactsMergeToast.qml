import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// The merge that can still be undone, or why it did not happen.
Rectangle {
    id: root

    readonly property bool waiting: ContactsMerge.pending !== null

    visible: waiting || ContactsMerge.failed !== null
    width: row.width + 2 * Look.space.md
    height: Look.control.md + Look.space.sm
    radius: Look.radiusNormal
    color: Theme.surfaceContainerHigh

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.space.md
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: "merge_type"
            size: Look.icon.md
            color: root.waiting ? Theme.primary : Theme.error
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "body"
            color: root.waiting ? Theme.onSurface : Theme.error
            text: root.waiting ? "Merging into " + Contacts.shown(ContactsMerge.pending?.name ?? "") + "…" : ContactsMerge.failed?.text ?? ""
        }
        Button {
            anchors.verticalCenter: parent.verticalCenter
            text: root.waiting ? "Undo" : "OK"
            kind: "tonal"
            size: "sm"
            onClicked: root.waiting ? ContactsMerge.undo() : ContactsMerge.failed = null
        }
    }
}
