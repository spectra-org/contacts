pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// A group: its members (the list's rows), Write to group, how the server
// keeps it, and the members a mail to it leaves out (no address) named.
Item {
    id: root

    readonly property var g: Contacts.group ?? ({})
    readonly property var noMail: Contacts.rows.filter(r => r.email === "")

    Column {
        anchors.fill: parent
        anchors.margins: Look.space.xl
        spacing: Look.space.lg

        Item {
            width: parent.width
            height: 72
            ContactsAvatar {
                group: true
                size: 72
            }
            Column {
                x: 72 + Look.space.xl
                width: parent.width - x - writeGroup.width - Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs
                Label {
                    role: "headlineLarge"
                    text: root.g.name ?? ""
                }
                Label {
                    width: parent.width
                    wrapMode: Text.Wrap
                    role: "body"
                    color: Theme.onSurfaceVariant
                    text: (root.g.members ?? []).length + " members · " + (root.g.with_email ?? 0) + " with email · " + ({
                            categories: "a Nextcloud group (categories)",
                            kind: "a group card (vCard 4)",
                            apple: "a group card (Apple)"
                        }[root.g.source] ?? "")
                }
            }
            Button {
                id: writeGroup
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                icon: "mail"
                text: "Write to group"
                size: "sm"
                enabled: !Contacts.hidden && (root.g.with_email ?? 0) > 0
                onClicked: Contacts.writeGroup(root.g.id)
            }
        }

        Rectangle {
            visible: root.noMail.length > 0 && !Contacts.hidden
            width: parent.width
            height: warn.implicitHeight + 2 * Look.space.sm
            radius: Look.radiusSmall
            color: Qt.alpha(Theme.yellow, 0.12)
            Row {
                id: warn
                x: Look.space.md
                width: parent.width - 2 * Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.sm
                Icon {
                    id: warnIcon
                    name: "warning"
                    color: Theme.yellow
                }
                Label {
                    width: warn.width - warnIcon.width - warn.spacing
                    role: "label"
                    color: Theme.yellow
                    wrapMode: Text.Wrap
                    text: root.noMail.length === 1 ? root.noMail[0].name + " has no email address and is left out when you write to the group." : root.noMail.length + " members have no email address and are left out when you write to the group: " + root.noMail.map(r => r.name).join(", ")
                }
            }
        }
        ContactsGroupEdit {
            visible: root.g.writable === true && !Contacts.hidden
        }
    }
}
