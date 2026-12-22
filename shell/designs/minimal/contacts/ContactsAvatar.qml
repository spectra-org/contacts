import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// A person's initials on a colour of their name, or a group's icon.
//   name:  whose; group: a group's look
Rectangle {
    id: root

    property string name: ""
    property bool group: false
    property int size: Look.control.sm

    readonly property var palette: [Theme.blue, Theme.green, Theme.yellow, Theme.sky, Theme.red, Theme.teal, Theme.mauve, Theme.peach]
    readonly property color tint: palette[[...name].reduce((s, c) => s + c.charCodeAt(0), 0) % palette.length]

    width: size
    height: size
    radius: size / 2
    color: group ? Qt.alpha(Theme.mauve, 0.22) : tint

    Label {
        anchors.centerIn: parent
        visible: !root.group
        role: root.size > 40 ? "headline" : root.size > 28 ? "bodyStrong" : "label"
        color: Theme.surface
        text: Contacts.initials(root.name)
    }
    Icon {
        anchors.centerIn: parent
        visible: root.group
        name: "group"
        size: root.size > 40 ? Look.icon.xl : Look.icon.md
        color: Theme.mauve
        filled: true
    }
}
