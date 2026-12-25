import QtQuick
import Quickshell.Widgets
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// A person's photo (the service's thumbnail), else their initials on a
// colour of their name, or a group's icon. While sharing: initials only.
//   name:  whose; photo: the thumbnail's path ("" none); group: a group's look
Rectangle {
    id: root

    property string name: ""
    property string photo: ""
    property bool group: false
    property int size: Look.control.sm

    readonly property var palette: [Theme.blue, Theme.green, Theme.yellow, Theme.sky, Theme.red, Theme.teal, Theme.mauve, Theme.peach]
    readonly property color tint: palette[[...name].reduce((s, c) => s + c.charCodeAt(0), 0) % palette.length]
    readonly property bool pictured: !group && !Contacts.hidden && photo !== "" && img.status === Image.Ready
    readonly property bool broken: img.status === Image.Error

    width: size
    height: size
    radius: size / 2
    color: group ? Qt.alpha(Theme.mauve, 0.22) : tint

    Label {
        anchors.centerIn: parent
        visible: !root.group && !root.pictured
        role: root.size > 40 ? "headline" : root.size > 28 ? "bodyStrong" : "label"
        color: Theme.surface
        text: Contacts.initials(root.name)
    }
    ClippingRectangle {
        anchors.fill: parent
        radius: root.radius
        color: "transparent"
        visible: root.pictured

        Image {
            id: img
            anchors.fill: parent
            source: !root.group && !Contacts.hidden && root.photo !== "" ? "file://" + root.photo.split("/").map(encodeURIComponent).join("/") : ""
            autoTransform: true
            sourceSize.width: root.size * 2
            sourceSize.height: root.size * 2
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            cache: true
            onStatusChanged: if (status === Image.Ready)
                Contacts.probeAt("photo")
        }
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
