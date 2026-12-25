pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The editor's rows of one kind (email, phone, website, …): the value, its
// label (home, work, any word; comma separated), the preferred star and
// remove. `lines` are the card's, edited in place; each keeps what it came
// with (`src`).
Column {
    id: root

    property string caption: ""
    property string placeholder: ""
    property var lines: []
    // Types every phone or address carries: kept, not shown.
    readonly property var quiet: ["internet", "voice"]

    function add(): void {
        lines = lines.concat([
            {
                value: "",
                kinds: [],
                pref: false
            }
        ]);
    }

    visible: lines.length > 0
    spacing: Look.space.xs

    Label {
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
        text: root.caption
    }
    Repeater {
        model: root.lines
        Row {
            id: line
            required property int index
            required property var modelData
            property bool pref: modelData.pref === true
            width: root.width
            spacing: Look.space.sm

            Field {
                width: line.width - kind.width - star.width - drop.width - 3 * line.spacing
                height: Look.control.md
                placeholder: root.placeholder
                text: line.modelData.value ?? ""
                onTextChanged: root.lines[line.index].value = text
            }
            Field {
                id: kind
                width: 128
                height: Look.control.md
                placeholder: "Label"
                text: (line.modelData.kinds ?? []).filter(k => !root.quiet.includes(k)).join(", ")
                // Only typing relabels the line.
                input.onTextEdited: root.lines[line.index].kinds = (line.modelData.kinds ?? []).filter(k => root.quiet.includes(k)).concat(text.split(",").map(k => k.trim()).filter(k => k !== ""))
            }
            IconButton {
                id: star
                size: "sm"
                anchors.verticalCenter: parent.verticalCenter
                kind: "plain"
                icon: "star"
                iconFilled: line.pref
                contentColor: line.pref ? Theme.primary : Theme.onSurfaceVariant
                accessibleName: "Preferred"
                onClicked: {
                    line.pref = !line.pref;
                    root.lines[line.index].pref = line.pref;
                }
            }
            IconButton {
                id: drop
                size: "sm"
                anchors.verticalCenter: parent.verticalCenter
                kind: "plain"
                icon: "close"
                accessibleName: "Remove"
                onClicked: root.lines = root.lines.filter((l, i) => i !== line.index)
            }
        }
    }
}
