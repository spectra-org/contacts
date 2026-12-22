pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// Edit a contact, or a new one (`contactId` ""; it goes to the shown
// book, else the first writable one). Names, company, title, addresses,
// numbers, birthday, note; everything else on the card stays. Save sends
// it with the card's ETag; a conflict or a refusal is said here.
Item {
    id: root

    property string contactId: ""
    signal done

    readonly property var c: contactId !== "" ? (Contacts.contact ?? {}) : ({})
    readonly property string book: Contacts.filter.startsWith("book:") && Contacts.books.find(b => "book:" + b.key === Contacts.filter)?.writable ? Contacts.filter.slice(5) : (Contacts.books.find(b => b.writable)?.key ?? "")
    property var emails: (c.emails ?? []).length > 0 ? c.emails.map(e => Object.assign({}, e)) : [
        {
            value: "",
            kinds: [],
            pref: false
        }
    ]
    property var phones: (c.phones ?? []).length > 0 ? c.phones.map(e => Object.assign({}, e)) : [
        {
            value: "",
            kinds: [],
            pref: false
        }
    ]
    property string error: ""
    property bool saving: false

    function save(): void {
        const input = {
            given: given.text,
            family: family.text,
            org: org.text,
            title: title.text,
            emails: emails.filter(e => e.value.trim() !== ""),
            phones: phones.filter(e => e.value.trim() !== ""),
            addresses: c.addresses ?? [],
            birthday: birthday.text,
            note: note.text
        };
        saving = true;
        error = "";
        Contacts.request("save", {
            id: contactId !== "" ? contactId : null,
            book: contactId === "" ? book : null,
            contact: input
        }, m => {
            root.saving = false;
            if (m.ok) {
                Contacts.open(m.id ?? root.contactId);
                root.done();
            } else
                root.error = ({
                        conflict: "Someone changed this contact meanwhile; it was synced again: check it and save once more.",
                        read_only: "This address book is read-only.",
                        offline: "The server can't be reached; nothing was saved.",
                        bad_request: "A name or a company is needed."
                    })[m.error] ?? "Not saved (" + (m.error ?? "error") + ").";
        });
    }

    component Labeled: Column {
        property alias label: cap.text
        default property alias field: slot.data
        spacing: Look.space.xs
        Label {
            id: cap
            role: "caption"
            color: Theme.outline
            font.capitalization: Font.AllUppercase
        }
        Item {
            id: slot
            width: parent.width
            height: Look.control.md
        }
    }

    StyledFlickable {
        anchors.fill: parent
        anchors.margins: Look.space.xl
        contentHeight: col.height
        clip: true

        Column {
            id: col
            width: parent.width
            spacing: Look.space.md

            Item {
                width: parent.width
                height: Look.control.md
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "headline"
                    text: root.contactId === "" ? "New contact" : "Edit contact"
                }
                Row {
                    anchors.right: parent.right
                    spacing: Look.space.sm
                    Button {
                        text: "Cancel"
                        kind: "tonal"
                        size: "sm"
                        onClicked: root.done()
                    }
                    Button {
                        text: root.saving ? "Saving…" : "Save"
                        size: "sm"
                        enabled: !root.saving && (given.text + family.text + org.text).trim() !== "" && (root.contactId !== "" || root.book !== "")
                        onClicked: root.save()
                    }
                }
            }
            Label {
                visible: root.error !== ""
                width: parent.width
                role: "label"
                color: Theme.error
                wrapMode: Text.Wrap
                text: root.error
            }
            Grid {
                width: parent.width
                columns: 2
                columnSpacing: Look.space.md
                rowSpacing: Look.space.md
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "First name"
                    Field {
                        id: given
                        anchors.fill: parent
                        text: root.c.given ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Last name"
                    Field {
                        id: family
                        anchors.fill: parent
                        text: root.c.family ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Company"
                    Field {
                        id: org
                        anchors.fill: parent
                        text: root.c.org ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Title"
                    Field {
                        id: title
                        anchors.fill: parent
                        text: root.c.title ?? ""
                    }
                }
            }
            Repeater {
                model: root.emails.length
                Labeled {
                    required property int index
                    width: col.width
                    label: index === 0 ? "Email" : ""
                    Field {
                        anchors.fill: parent
                        placeholder: "name@example.org"
                        icon: root.emails[parent.parent.index]?.pref ? "star" : ""
                        text: root.emails[parent.parent.index]?.value ?? ""
                        onTextChanged: root.emails[parent.parent.index].value = text
                    }
                }
            }
            Repeater {
                model: root.phones.length
                Labeled {
                    required property int index
                    width: col.width
                    label: index === 0 ? "Phone" : ""
                    Field {
                        anchors.fill: parent
                        text: root.phones[parent.parent.index]?.value ?? ""
                        onTextChanged: root.phones[parent.parent.index].value = text
                    }
                }
            }
            Row {
                spacing: Look.space.sm
                Button {
                    icon: "add"
                    text: "Email"
                    kind: "tonal"
                    size: "sm"
                    onClicked: root.emails = root.emails.concat([
                        {
                            value: "",
                            kinds: [],
                            pref: false
                        }
                    ])
                }
                Button {
                    icon: "add"
                    text: "Phone"
                    kind: "tonal"
                    size: "sm"
                    onClicked: root.phones = root.phones.concat([
                        {
                            value: "",
                            kinds: [],
                            pref: false
                        }
                    ])
                }
            }
            Labeled {
                width: col.width
                label: "Birthday"
                Field {
                    id: birthday
                    anchors.fill: parent
                    placeholder: "YYYY-MM-DD"
                    text: root.c.birthday ?? ""
                }
            }
            Labeled {
                width: col.width
                label: "Note"
                Field {
                    id: note
                    anchors.fill: parent
                    text: root.c.note ?? ""
                }
            }
        }
    }
}
