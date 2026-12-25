pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// The editor's groups: a press puts the contact in or out, New group names
// one more. Applied after the contact is saved, one group at a time.
Column {
    id: root

    property string book: ""
    // The ids the contact is in as the editor opened.
    property var was: []
    property var chosen: was.slice()
    readonly property var groups: Contacts.groups.filter(g => g.book === book && g.writable)

    // Puts contact `id` where `chosen` says, then calls done(error or "").
    function apply(id: string, done: var): void {
        const changed = groups.map(g => g.id).filter(g => chosen.includes(g) !== was.includes(g));
        const fresh = name.text.trim();
        const next = () => {
            const group = changed.shift();
            if (group === undefined) {
                if (fresh === "")
                    return done("");
                return Contacts.request("save_group", {
                    id: null,
                    book: root.book,
                    name: fresh,
                    members: [id]
                }, m => done(m.ok ? "" : (m.error ?? "error")));
            }
            // Its members as they are now (the save may have changed them).
            Contacts.request("groups", {}, list => {
                const g = (list.groups ?? []).find(g => g.id === group);
                if (!g)
                    return next();
                const members = g.members.filter(m => m !== id).concat(root.chosen.includes(group) ? [id] : []);
                Contacts.request("save_group", {
                    id: g.id,
                    book: null,
                    name: g.name,
                    members: members
                }, m => m.ok ? next() : done(m.error ?? "error"));
            });
        };
        next();
    }

    spacing: Look.space.xs

    Label {
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
        text: "Groups"
    }
    Flow {
        width: parent.width
        spacing: Look.space.sm
        Repeater {
            model: root.groups
            Button {
                required property var modelData
                readonly property bool on: root.chosen.includes(modelData.id)
                size: "sm"
                kind: on ? "filled" : "tonal"
                icon: on ? "check" : "add"
                text: modelData.name
                onClicked: root.chosen = on ? root.chosen.filter(g => g !== modelData.id) : root.chosen.concat([modelData.id])
            }
        }
        Field {
            id: name
            width: 160
            height: Look.control.sm
            placeholder: "New group"
        }
    }
}
