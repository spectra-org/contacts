import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The note, as many lines as it has (a Field holds one).
Column {
    id: root

    property alias text: edit.text

    spacing: Look.space.xs

    Label {
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
        text: "Note"
    }
    Rectangle {
        width: parent.width
        height: Math.max(2 * Look.control.md, edit.implicitHeight + 2 * Look.space.sm)
        radius: Look.radiusSmall
        color: Theme.surfaceContainerHigh
        border.width: edit.activeFocus ? Look.stroke.ring : 0
        border.color: Theme.primary

        TextEdit {
            id: edit
            x: Look.space.md
            y: Look.space.sm
            width: parent.width - 2 * Look.space.md
            height: parent.height - 2 * Look.space.sm
            activeFocusOnTab: true
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.Wrap
            color: Theme.onSurface
            selectionColor: Theme.primary
            selectedTextColor: Theme.onPrimary
            font.family: Look.fontFamily
            font.pixelSize: Look.type.input.size
            font.weight: Look.type.input.weight
            Keys.onTabPressed: edit.nextItemInFocusChain(true).forceActiveFocus()
            Keys.onBacktabPressed: edit.nextItemInFocusChain(false).forceActiveFocus()
        }
    }
}
