pragma ComponentBehavior: Bound

import Quickshell
import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// A contact: name, company, every address, number and postal address,
// birthday, groups, its address book; Write (Mail), Edit. While sharing:
// initials only, no facts.
Item {
    id: root

    readonly property var c: Contacts.contact ?? ({})
    signal edit

    // Delete asks for a second press; a refusal is said under the button.
    property bool deleting: false
    property bool sending: false
    property string error: ""
    readonly property string shownId: c.id ?? ""
    onShownIdChanged: {
        deleting = false;
        sending = false;
        error = "";
    }

    function remove(): void {
        if (!deleting) {
            deleting = true;
            return;
        }
        const id = shownId;
        sending = true;
        error = "";
        Contacts.request("delete", {
            id: id
        }, m => {
            if (m.ok) {
                if (Contacts.selected === id)
                    Contacts.open("");
            } else if (root.shownId === id) {
                root.sending = false;
                root.deleting = false;
                root.error = Contacts.refusal(m.error ?? "error");
            }
        });
    }

    function kinds(l: var): string {
        return (l.kinds ?? []).concat(l.pref ? ["preferred"] : []).join(", ");
    }

    StyledFlickable {
        anchors.fill: parent
        anchors.margins: Look.space.xl
        contentHeight: col.height
        clip: true

        Column {
            id: col
            width: parent.width
            spacing: Look.space.lg

            Item {
                width: parent.width
                height: 72
                ContactsAvatar {
                    name: root.c.name ?? ""
                    photo: root.c.photo ?? ""
                    size: 72
                }
                Column {
                    x: 72 + Look.space.xl
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Look.space.xs
                    Label {
                        role: "headlineLarge"
                        text: Contacts.shown(root.c.name ?? "")
                    }
                    Label {
                        visible: !Contacts.hidden && text !== ""
                        role: "body"
                        color: Theme.onSurfaceVariant
                        text: [root.c.title, root.c.role, root.c.department, root.c.org].filter(s => s).join(" · ")
                    }
                }
                Row {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Look.space.sm
                    Button {
                        icon: "mail"
                        text: "Write"
                        size: "sm"
                        enabled: !Contacts.hidden && (root.c.emails ?? []).length > 0
                        onClicked: Contacts.write([root.c.emails.find(e => e.pref)?.value ?? root.c.emails[0].value])
                    }
                    Button {
                        icon: "edit"
                        text: "Edit"
                        kind: "tonal"
                        size: "sm"
                        enabled: root.c.writable === true && !Contacts.hidden
                        onClicked: root.edit()
                    }
                }
            }

            Column {
                width: parent.width
                visible: !Contacts.hidden
                Repeater {
                    model: root.c.emails ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Email"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                Repeater {
                    model: root.c.phones ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Phone"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                Repeater {
                    model: root.c.addresses ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Address"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                Repeater {
                    model: root.c.urls ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Website"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                Repeater {
                    model: root.c.impps ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Chat"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                Repeater {
                    model: root.c.related ?? []
                    ContactsFact {
                        required property var modelData
                        key: "Related"
                        value: modelData.value
                        note: root.kinds(modelData)
                    }
                }
                ContactsFact {
                    visible: (root.c.nickname ?? "") !== ""
                    key: "Nickname"
                    value: root.c.nickname ?? ""
                }
                ContactsFact {
                    visible: (root.c.anniversary ?? "") !== ""
                    key: "Anniversary"
                    value: Contacts.birthday(root.c.anniversary ?? "")
                }
                ContactsFact {
                    visible: (root.c.birthday ?? "") !== ""
                    key: "Birthday"
                    value: Contacts.birthday(root.c.birthday ?? "")
                }
                ContactsFact {
                    visible: (root.c.note ?? "") !== ""
                    key: "Note"
                    value: root.c.note ?? ""
                }
                ContactsFact {
                    visible: (root.c.groups ?? []).length > 0
                    key: "Groups"
                    value: (root.c.groups ?? []).map(g => Contacts.groups.find(x => x.id === g)?.name ?? "").filter(n => n).join(", ")
                }
                ContactsFact {
                    visible: !Contacts.oneSource || !root.c.writable
                    key: "Address book"
                    value: Contacts.books.find(b => b.key === root.c.book)?.name ?? root.c.book ?? ""
                    note: root.c.writable ? "" : "read-only"
                }
            }
            Button {
                visible: root.c.writable === true && !Contacts.hidden
                icon: "delete"
                text: root.sending ? "Deleting…" : root.deleting ? "Press again to delete" : "Delete contact"
                kind: "tonal"
                size: "sm"
                enabled: !root.sending
                onClicked: root.remove()
            }
            Label {
                visible: root.error !== ""
                width: parent.width
                role: "label"
                color: Theme.error
                wrapMode: Text.Wrap
                text: root.error
            }
            Label {
                width: parent.width
                role: "label"
                color: Theme.outline
                wrapMode: Text.Wrap
                text: Contacts.hidden ? "Hidden while the screen is shared" : "Fields Contacts doesn't show are kept as they are on the server"
            }
        }
    }
}
