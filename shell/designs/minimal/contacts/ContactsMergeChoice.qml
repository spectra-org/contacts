import QtQuick
import "../../../core"
import "../blocks"
import ".."

// One line of the merge dialog: a radio or a check box, a value and where
// it is from.
ListRow {
    id: root

    property bool on: false
    property bool radio: false
    property string value: ""
    property string from: ""

    height: Look.control.sm
    radius: Look.radiusSmall
    tabStop: true
    Accessible.name: value + (on ? ", taken" : "")

    Icon {
        id: mark
        x: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        name: root.radio ? (root.on ? "radio_button_checked" : "radio_button_unchecked") : (root.on ? "check_box" : "check_box_outline_blank")
        size: Look.icon.md
        color: root.on ? Theme.primary : Theme.outline
    }
    Label {
        x: mark.x + mark.width + Look.space.md
        width: origin.x - x - Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        elide: Text.ElideRight
        role: "body"
        text: root.value
    }
    Label {
        id: origin
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        role: "caption"
        color: Theme.outline
        text: root.from
    }
}
