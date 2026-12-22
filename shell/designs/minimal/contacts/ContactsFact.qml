import QtQuick
import "../../../core"
import "../blocks"
import ".."

// One line of facts: its kind on the left, the value, a note after it.
Item {
    id: root

    property string key: ""
    property string value: ""
    property string note: ""
    default property alias extra: more.data

    width: parent?.width ?? 0
    height: Math.max(Look.control.lg, val.implicitHeight + 2 * Look.space.sm)

    Label {
        width: 96
        anchors.verticalCenter: parent.verticalCenter
        role: "label"
        color: Theme.outline
        text: root.key
    }
    Label {
        id: val
        x: 96 + Look.space.md
        width: parent.width - x - more.width
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: root.value + (root.note !== "" ? "  ·  " + root.note : "")
    }
    Row {
        id: more
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs
    }
    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        color: Theme.outlineVariant
    }
}
