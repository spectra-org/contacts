pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Dialogs
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// The editor's picture: press it (or "Add photo") to pick one, or drop an
// image on it. Nothing is written until Save.
//   name: whose initials; current: the thumbnail's path; has: the card has
//   a picture; change: null left as it is, "" removed, else the picked file
Row {
    id: root

    property string name: ""
    property string current: ""
    property bool has: false
    property var change: null
    readonly property bool shows: change === null ? has : change !== ""

    spacing: Look.space.lg

    function take(path: string): void {
        if (path !== "")
            change = path;
    }
    // The desktop's file chooser, asked by the service; ours without one.
    function pick(): void {
        Contacts.request("pick_photo", {}, m => {
            if (!root)
                return;
            if (m.fallback)
                dialog.open();
            else
                root.take(m.path ?? "");
        });
    }
    function path(url: url): string {
        const s = url.toString();
        return s.startsWith("file://") ? decodeURIComponent(s.slice(7)) : "";
    }

    Item {
        width: face.width
        height: face.height

        ContactsAvatar {
            id: face
            size: 72
            name: root.name
            photo: root.change === null ? root.current : root.change
            border.width: drop.containsDrag ? 2 : 0
            border.color: Theme.blue
        }
        Rectangle {
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            width: Look.control.sm - Look.space.sm
            height: width
            radius: width / 2
            color: Theme.surface
            Icon {
                anchors.centerIn: parent
                name: "edit"
                size: Look.icon.sm
                color: Theme.blue
            }
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: root.pick()
        }
        DropArea {
            id: drop
            anchors.fill: parent
            onDropped: d => {
                if (d.hasUrls)
                    root.take(root.path(d.urls[0]));
            }
        }
    }
    Column {
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs
        Row {
            spacing: Look.space.sm
            Button {
                text: root.shows ? "Change photo" : "Add photo"
                kind: "tonal"
                size: "sm"
                onClicked: root.pick()
            }
            Button {
                visible: root.shows
                text: "Remove"
                kind: "tonal"
                size: "sm"
                onClicked: root.change = ""
            }
        }
        Label {
            visible: face.broken
            role: "caption"
            color: Theme.error
            text: "This file is not a picture."
        }
    }

    FileDialog {
        id: dialog
        title: "Choose a picture"
        // As Mail: the native GTK one aborts without GSettings schemas.
        options: FileDialog.DontUseNativeDialog
        fileMode: FileDialog.OpenFile
        nameFilters: ["Images (*.jpg *.jpeg *.png *.webp *.gif)", "All files (*)"]
        onAccepted: root.take(root.path(selectedFile))
    }
}
