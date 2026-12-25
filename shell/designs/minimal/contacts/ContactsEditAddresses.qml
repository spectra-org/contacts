pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The editor's postal addresses: street, postal code and city, region and
// country, with the label and remove. `parts` as vCard's ADR (PO box and
// extension are kept, not shown).
Column {
    id: root

    property var lines: []

    function add(): void {
        lines = lines.concat([
            {
                value: "",
                kinds: [],
                pref: false,
                parts: ["", "", "", "", "", "", ""]
            }
        ]);
    }

    visible: lines.length > 0
    spacing: Look.space.sm

    Label {
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
        text: "Address"
    }
    Repeater {
        model: root.lines
        Column {
            id: address
            required property int index
            required property var modelData
            width: root.width
            spacing: Look.space.xs

            Row {
                width: parent.width
                spacing: Look.space.sm
                Part {
                    width: parent.width - kind.width - drop.width - 2 * parent.spacing
                    at: 2
                    placeholder: "Street"
                }
                Field {
                    id: kind
                    width: 128
                    height: Look.control.md
                    placeholder: "Label"
                    text: (address.modelData.kinds ?? []).join(", ")
                    input.onTextEdited: root.lines[address.index].kinds = text.split(",").map(k => k.trim()).filter(k => k !== "")
                }
                IconButton {
                    id: drop
                    size: "sm"
                    anchors.verticalCenter: parent.verticalCenter
                    kind: "plain"
                    icon: "close"
                    accessibleName: "Remove"
                    onClicked: root.lines = root.lines.filter((l, i) => i !== address.index)
                }
            }
            Row {
                width: parent.width
                spacing: Look.space.sm
                Part {
                    width: 128
                    at: 5
                    placeholder: "Postal code"
                }
                Part {
                    width: parent.width - 128 - parent.spacing
                    at: 3
                    placeholder: "City"
                }
            }
            Row {
                width: parent.width
                spacing: Look.space.sm
                Part {
                    width: (parent.width - parent.spacing) / 2
                    at: 4
                    placeholder: "Region"
                }
                Part {
                    width: (parent.width - parent.spacing) / 2
                    at: 6
                    placeholder: "Country"
                }
            }
        }
    }

    component Part: Field {
        required property int at
        height: Look.control.md
        text: address.modelData.parts?.[at] ?? ""
        onTextChanged: {
            const p = root.lines[address.index].parts;
            if (p)
                p[at] = text;
        }
    }
}
