pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// Edit a contact, or a new one (`contactId` ""; it goes to the chosen
// book). Everything the app shows can be changed; the rest of the card
// stays. Save sends it with the version it started from: a conflict or a
// refusal is said here.
Item {
    id: root

    property string contactId: ""
    signal done

    // The contact as it was opened: a sync meanwhile doesn't rewrite what
    // is being typed.
    property var c: ({})
    property string book: ""
    readonly property var writable: Contacts.books.filter(b => b.writable)
    // Name and company fields most cards don't use.
    property bool more: false
    property string error: ""
    property bool saving: false
    property bool deleting: false
    property string deleteError: ""
    readonly property alias flick: flickable

    Component.onCompleted: {
        const from = contactId !== "" ? (Contacts.contact ?? {}) : {};
        const shown = Contacts.filter.startsWith("book:") ? Contacts.filter.slice(5) : "";
        book = from.book ?? (writable.find(b => b.key === shown) ?? writable[0])?.key ?? "";
        const copy = l => (l ?? []).map(e => Object.assign({}, e, {
                    kinds: (e.kinds ?? []).slice(),
                    parts: e.parts?.slice()
                }));
        const start = (list, l) => {
            list.lines = copy(l);
            if (list.lines.length === 0 && contactId === "")
                list.add();
        };
        c = from;
        start(emails, c.emails);
        start(phones, c.phones);
        addresses.lines = copy(c.addresses);
        urls.lines = copy(c.urls);
        chats.lines = copy(c.impps);
        related.lines = copy(c.related);
        note.text = c.note ?? "";
    }

    // A new contact needs a name; one that came without may stay so.
    function nameable(): bool {
        const typed = (given.text + family.text + middle.text + nickname.text + org.text).trim() !== "";
        const had = [c.given, c.family, c.middle, c.nickname, c.org, c.prefix, c.suffix].some(v => (v ?? "") !== "");
        return typed || (contactId !== "" && !had);
    }

    function input(): var {
        const filled = l => l.lines.filter(e => (e.value ?? "").trim() !== "");
        return {
            given: given.text,
            family: family.text,
            prefix: prefix.text,
            middle: middle.text,
            suffix: suffix.text,
            nickname: nickname.text,
            org: org.text,
            department: department.text,
            title: title.text,
            role: role.text,
            emails: filled(emails),
            phones: filled(phones),
            addresses: addresses.lines.filter(a => (a.parts ?? []).some(p => p.trim() !== "")),
            urls: filled(urls),
            impps: filled(chats),
            related: filled(related),
            birthday: birthday.text,
            anniversary: anniversary.text,
            note: note.text,
            etag: c.etag ?? null
        };
    }

    function fail(e: string): void {
        saving = false;
        error = ({
                conflict: "Someone changed this contact meanwhile; it was synced again: Cancel and edit it once more.",
                read_only: "This address book is read-only.",
                offline: "The server can't be reached; nothing was saved.",
                bad_request: "A name or a company is needed.",
                bad_photo: "That file can't be used as a picture."
            })[e] ?? "Not saved (" + e + ").";
    }

    function save(): void {
        const contact = input();
        if (picture.change !== null)
            contact.photo_file = picture.change;
        saving = true;
        error = "";
        Contacts.request("save", {
            id: contactId !== "" ? contactId : null,
            book: book,
            contact: contact
        }, m => {
            if (!m.ok)
                return root.fail(m.error ?? "error");
            const id = m.id ?? root.contactId;
            // A moved card takes its categories along.
            const moved = root.contactId !== "" && root.book !== root.c.book;
            const finish = e => {
                root.saving = false;
                Contacts.open(id);
                if (e === "")
                    root.done();
                else
                    root.error = "Saved, but a group could not be changed (" + e + ").";
            };
            if (moved)
                finish("");
            else
                groups.apply(id, finish);
        });
    }

    function remove(): void {
        if (!deleting) {
            deleting = true;
            return;
        }
        saving = true;
        deleteError = "";
        Contacts.request("delete", {
            id: contactId
        }, m => {
            if (!m.ok) {
                root.saving = false;
                root.deleting = false;
                root.deleteError = Contacts.refusal(m.error ?? "error");
                Qt.callLater(() => flickable.contentY = Math.max(0, flickable.contentHeight - flickable.height));
                return;
            }
            Contacts.open("");
            root.done();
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
        id: flickable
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
                        enabled: !root.saving && root.nameable() && root.book !== ""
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
            ContactsPhotoEdit {
                id: picture
                name: (given.text + " " + family.text).trim() || org.text
                current: root.c.photo ?? ""
                has: root.c.has_photo ?? false
            }
            Row {
                visible: root.writable.length > 1 && root.writable.some(b => b.key === root.book)
                spacing: Look.space.sm
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "label"
                    color: Theme.outline
                    text: "Address book"
                }
                Repeater {
                    model: root.writable
                    Button {
                        required property var modelData
                        size: "sm"
                        kind: root.book === modelData.key ? "filled" : "tonal"
                        text: modelData.name
                        onClicked: root.book = modelData.key
                    }
                }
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
                    label: "Prefix"
                    visible: root.more || (root.c.prefix ?? "") !== ""
                    Field {
                        id: prefix
                        anchors.fill: parent
                        text: root.c.prefix ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Middle name"
                    visible: root.more || (root.c.middle ?? "") !== ""
                    Field {
                        id: middle
                        anchors.fill: parent
                        text: root.c.middle ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Suffix"
                    visible: root.more || (root.c.suffix ?? "") !== ""
                    Field {
                        id: suffix
                        anchors.fill: parent
                        text: root.c.suffix ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Nickname"
                    visible: root.more || (root.c.nickname ?? "") !== ""
                    Field {
                        id: nickname
                        anchors.fill: parent
                        text: root.c.nickname ?? ""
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
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Department"
                    visible: root.more || (root.c.department ?? "") !== ""
                    Field {
                        id: department
                        anchors.fill: parent
                        text: root.c.department ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Role"
                    visible: root.more || (root.c.role ?? "") !== ""
                    Field {
                        id: role
                        anchors.fill: parent
                        text: root.c.role ?? ""
                    }
                }
            }
            Button {
                visible: !root.more
                icon: "add"
                text: "More name and work fields"
                kind: "tonal"
                size: "sm"
                onClicked: root.more = true
            }
            ContactsEditLines {
                id: emails
                width: col.width
                caption: "Email"
                placeholder: "name@example.org"
            }
            ContactsEditLines {
                id: phones
                width: col.width
                caption: "Phone"
                placeholder: "Number"
            }
            ContactsEditAddresses {
                id: addresses
                width: col.width
            }
            ContactsEditLines {
                id: urls
                width: col.width
                caption: "Website"
                placeholder: "https://"
            }
            ContactsEditLines {
                id: chats
                width: col.width
                caption: "Chat"
                placeholder: "xmpp:name@example.org"
            }
            ContactsEditLines {
                id: related
                width: col.width
                caption: "Related"
                placeholder: "Name"
            }
            Flow {
                width: parent.width
                spacing: Look.space.sm
                Button {
                    icon: "add"
                    text: "Email"
                    kind: "tonal"
                    size: "sm"
                    onClicked: emails.add()
                }
                Button {
                    icon: "add"
                    text: "Phone"
                    kind: "tonal"
                    size: "sm"
                    onClicked: phones.add()
                }
                Button {
                    icon: "add"
                    text: "Address"
                    kind: "tonal"
                    size: "sm"
                    onClicked: addresses.add()
                }
                Button {
                    icon: "add"
                    text: "Website"
                    kind: "tonal"
                    size: "sm"
                    onClicked: urls.add()
                }
                Button {
                    icon: "add"
                    text: "Chat"
                    kind: "tonal"
                    size: "sm"
                    onClicked: chats.add()
                }
                Button {
                    icon: "add"
                    text: "Related"
                    kind: "tonal"
                    size: "sm"
                    onClicked: related.add()
                }
            }
            Grid {
                width: parent.width
                columns: 2
                columnSpacing: Look.space.md
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Birthday"
                    Field {
                        id: birthday
                        anchors.fill: parent
                        placeholder: "YYYY-MM-DD"
                        text: root.c.birthday ?? ""
                    }
                }
                Labeled {
                    width: (col.width - Look.space.md) / 2
                    label: "Anniversary"
                    Field {
                        id: anniversary
                        anchors.fill: parent
                        placeholder: "YYYY-MM-DD"
                        text: root.c.anniversary ?? ""
                    }
                }
            }
            ContactsEditNote {
                id: note
                width: col.width
            }
            ContactsEditGroups {
                id: groups
                width: col.width
                visible: root.contactId === "" || root.book === root.c.book
                book: root.book
                was: root.c.groups ?? []
            }
            Button {
                visible: root.contactId !== ""
                icon: "delete"
                text: root.deleting ? "Press again to delete" : "Delete contact"
                kind: "tonal"
                size: "sm"
                enabled: !root.saving
                onClicked: root.remove()
            }
            Label {
                visible: root.deleteError !== ""
                width: parent.width
                role: "label"
                color: Theme.error
                wrapMode: Text.Wrap
                text: root.deleteError
            }
        }
    }
}
