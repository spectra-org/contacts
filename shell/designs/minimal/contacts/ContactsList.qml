pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// CW1's list: the shown book's or group's people (all by default), a
// search over names, addresses, numbers and companies, letter headings.
// A row: photo or initials, the name, one quiet line (the preferred
// address, else the phone; C2 CL1a). While sharing: initials only.
Item {
    id: root

    function search(): void {
        field.input.forceActiveFocus();
    }

    readonly property string title: Contacts.group ? Contacts.group.name : Contacts.filter.startsWith("book:") ? (Contacts.books.find(b => "book:" + b.key === Contacts.filter)?.name ?? "") : "All contacts"

    Row {
        id: head
        x: Look.space.lg
        y: Look.space.lg
        spacing: Look.space.sm
        Label {
            role: "headline"
            text: root.title
        }
        Label {
            anchors.baseline: parent.children[0].baseline
            role: "label"
            color: Theme.outline
            text: list.count === 1 ? "1 contact" : list.count + " contacts"
        }
    }

    Field {
        id: field
        x: Look.space.lg
        y: head.y + head.height + Look.space.md
        width: parent.width - 2 * Look.space.lg
        icon: "search"
        placeholder: "Search names, addresses, companies"
        onTextChanged: Contacts.query = text
    }

    StyledListView {
        id: list
        x: Look.space.sm
        y: field.y + field.height + Look.space.sm
        width: parent.width - 2 * Look.space.sm
        height: parent.height - y
        clip: true
        model: Contacts.rows
        // A probe: the first frame with rows in it.
        Connections {
            target: Contacts.probe && list.count > 0 ? list.Window.window : null
            function onFrameSwapped() {
                Contacts.probeAt("drawn");
            }
        }
        delegate: Column {
            id: cell
            required property var modelData
            required property int index
            readonly property string letter: Contacts.letter(modelData.name)
            width: list.width

            Label {
                visible: !Contacts.hidden && (cell.index === 0 || Contacts.letter(Contacts.rows[cell.index - 1]?.name) !== cell.letter)
                leftPadding: Look.space.md
                topPadding: Look.space.sm
                bottomPadding: Look.space.xs
                role: "caption"
                color: Theme.outline
                text: cell.letter
            }
            ListRow {
                id: row
                readonly property var modelData: cell.modelData
                width: list.width
                height: Look.control.lg
                radius: Look.radiusSmall
                selected: Contacts.selected === modelData.id
                Accessible.name: Contacts.shown(modelData.name)
                onClicked: Contacts.open(modelData.id)

                ContactsAvatar {
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    name: row.modelData.name
                    photo: row.modelData.photo ?? ""
                }
                Column {
                    x: Look.space.md + Look.control.sm + Look.space.md
                    width: parent.width - x - Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    Label {
                        width: parent.width
                        role: "body"
                        color: row.fg
                        elide: Text.ElideRight
                        text: Contacts.shown(row.modelData.name)
                    }
                    Label {
                        width: parent.width
                        visible: !Contacts.hidden && text !== ""
                        role: "bodySmall"
                        color: row.fgVariant
                        elide: Text.ElideRight
                        text: row.modelData.email || row.modelData.phone || ""
                    }
                }
            }
        }
    }
}
