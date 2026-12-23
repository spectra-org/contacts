pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// CW1's sidebar: New contact, All contacts, the address books per
// account (none with one shown book: a one-source look, C2), the groups
// (any of the three forms), Accounts at the foot.
//   host: the view (newContact, page)
Rectangle {
    id: side

    property var host: null

    width: 248
    color: Theme.surfaceContainer

    component Row_: ListRow {
        id: r
        property string icon: ""
        property string label: ""
        property string count: ""
        property string key: ""
        property color dot: "transparent"
        width: parent?.width ?? 0
        height: Look.control.sm
        radius: Look.radiusSmall
        selected: key !== "" && Contacts.filter === key && side.host?.page === ""
        Accessible.name: label
        onClicked: {
            if (key === "")
                return;
            side.host.page = "";
            side.host.editing = false;
            Contacts.show(key);
        }
        Icon {
            x: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            visible: r.icon !== ""
            name: r.icon
            size: Look.icon.md
            color: r.selected ? Theme.primary : r.fgVariant
            filled: r.selected
        }
        Rectangle {
            x: Look.space.sm + 5
            anchors.verticalCenter: parent.verticalCenter
            visible: r.icon === ""
            width: 10
            height: 10
            radius: 5
            color: r.dot
        }
        Label {
            x: Look.space.sm + Look.icon.md + Look.space.md
            width: parent.width - x - 40
            anchors.verticalCenter: parent.verticalCenter
            role: "body"
            color: r.fg
            elide: Text.ElideRight
            text: r.label
        }
        Label {
            anchors.right: parent.right
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            color: Theme.outline
            text: r.count
        }
    }

    component Head: Label {
        width: parent.width
        topPadding: Look.space.md
        bottomPadding: Look.space.xs
        leftPadding: Look.space.sm
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
    }

    StyledFlickable {
        x: Look.space.md
        y: Look.space.lg
        width: parent.width - 2 * Look.space.md
        height: parent.height - y - foot.height - Look.space.md
        contentHeight: col.height
        clip: true

        Column {
            id: col
            width: parent.width
            spacing: 2

            Button {
                width: parent.width
                icon: "person_add"
                text: "New contact"
                kind: "tonal"
                enabled: !Contacts.hidden && Contacts.books.some(b => b.writable)
                onClicked: side.host.newContact()
            }
            Item {
                width: 1
                height: Look.space.md
            }
            Row_ {
                icon: "contacts"
                label: "All contacts"
                key: "all"
                count: String(Contacts.info.contacts ?? 0)
            }
            Repeater {
                model: Contacts.oneSource ? [] : Contacts.info.accounts ?? []
                delegate: Column {
                    id: acc
                    required property var modelData
                    width: col.width
                    spacing: 2
                    Head {
                        text: acc.modelData.name
                    }
                    Repeater {
                        model: (acc.modelData.books ?? []).filter(b => b.enabled !== false)
                        delegate: Row_ {
                            required property var modelData
                            dot: Theme.blue
                            label: modelData.name
                            key: "book:" + modelData.key
                            count: String(modelData.contacts)
                        }
                    }
                }
            }
            Head {
                visible: Contacts.groups.length > 0
                text: "Groups"
            }
            Repeater {
                model: Contacts.groups
                delegate: Row_ {
                    required property var modelData
                    icon: "group"
                    label: modelData.name
                    key: "group:" + modelData.id
                    count: String(modelData.members.length)
                }
            }
        }
    }

    Row_ {
        id: foot
        x: Look.space.md
        y: parent.height - height - Look.space.md
        width: parent.width - 2 * Look.space.md
        icon: "manage_accounts"
        label: "Accounts"
        count: ContactsAccounts.note
        selected: side.host?.page === "accounts"
        onClicked: side.host.page = "accounts"
    }
}
