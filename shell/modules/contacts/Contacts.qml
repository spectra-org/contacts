pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell
import QtQuick

// The window's data: the state (accounts, books, counts), the list, the
// groups and the open contact, asked of the service and asked again on
// `changed`. Names and addresses live here and in the service only. A
// gallery sets `fake` ({info, rows, groups, contacts}) and nothing is sent.
Singleton {
    id: root

    property var fake: null
    readonly property var info: fake?.info ?? ContactsLink.info ?? ({})
    readonly property bool connected: fake !== null || ContactsLink.connected
    // While a screen is shared: initials only, no addresses or numbers.
    readonly property bool hidden: info.private === "initials"
    readonly property real nowMs: now.getTime()
    property date now: new Date()

    // What the list shows: "all", "book:<key>" or "group:<id>"; and the
    // search words.
    property string filter: "all"
    property string query: ""
    property var rows: []
    property var groups: []
    // The detail pane: a contact id, or "" (the group of `filter`, or none).
    property string selected: ""
    property var contact: null

    readonly property var group: filter.startsWith("group:") ? (groups.find(g => g.id === filter.slice(6)) ?? null) : null
    // The shown address books (hidden ones, `enabled: false`, are only
    // named on the accounts page); one: the window looks like a one-source app.
    readonly property var books: (info.accounts ?? []).reduce((all, a) => all.concat((a.books ?? []).filter(b => b.enabled !== false)), [])
    readonly property bool oneSource: books.length <= 1

    Timer {
        interval: 60000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }

    // A probe (SPECTRA_CONTACTS_PROBE=1): when each step to the first rows
    // happened (times only, nothing of a contact).
    readonly property bool probe: Quickshell.env("SPECTRA_CONTACTS_PROBE") === "1"
    property var probed: ({})
    function probeAt(stage: string): void {
        if (!probe || probed[stage])
            return;
        probed[stage] = true;
        console.log("CONTACTS PROBE at " + stage + " " + Date.now());
    }

    property int seq: 0
    property var pending: ({})

    // Sends `type` with `fields` and a fresh `req`; cb(reply) on its answer.
    function request(type: string, fields: var, cb: var): string {
        if (fake !== null)
            return "";
        const req = "w" + (++seq);
        if (cb)
            pending[req] = cb;
        ContactsLink.send(Object.assign({
            type: type,
            req: req
        }, fields));
        return req;
    }

    // The answer to `req` is no longer wanted (or never comes).
    function forget(req: string): void {
        delete pending[req];
    }

    // Why a delete was refused.
    function refusal(e: string): string {
        return ({
                conflict: "Someone changed this contact meanwhile; it was synced again: press delete once more.",
                read_only: "This address book is read-only.",
                offline: "The server can't be reached; nothing was deleted."
            })[e] ?? "Not deleted (" + e + ").";
    }

    // Same content: the same array, so the list and the sidebar keep their rows.
    function setRows(r: var): void {
        if (JSON.stringify(r) !== JSON.stringify(rows))
            rows = r;
    }
    function setGroups(g: var): void {
        if (JSON.stringify(g) !== JSON.stringify(groups))
            groups = g;
    }

    function refresh(): void {
        if (fake !== null) {
            setRows(fake.rows ?? []);
            setGroups(fake.groups ?? []);
            contact = (fake.contacts ?? {})[selected] ?? null;
            return;
        }
        const f = filter;
        request("list", {
            book: f.startsWith("book:") ? f.slice(5) : null,
            group: f.startsWith("group:") ? f.slice(6) : null,
            query: query
        }, m => {
            root.setRows(m.contacts ?? []);
            if (root.rows.length > 0)
                root.probeAt("listed");
        });
        request("groups", {}, m => root.setGroups(m.groups ?? []));
        open(selected);
    }

    function open(id: string): void {
        selected = id;
        if (id === "") {
            contact = null;
            return;
        }
        if (fake !== null) {
            contact = (fake.contacts ?? {})[id] ?? null;
            return;
        }
        request("get", {
            id: id
        }, m => {
            if (m.contact?.id === root.selected)
                root.contact = m.contact;
        });
    }

    // One contact in All contacts, the search cleared (Open in Contacts).
    function reveal(id: string): void {
        query = "";
        show("all");
        open(id);
    }

    function show(f: string): void {
        filter = f;
        selected = "";
        contact = null;
        refresh();
    }

    onQueryChanged: refresh()
    onFakeChanged: refresh()

    // Initials for the sharing rule and the avatars.
    function initials(name: string): string {
        return (name ?? "").split(/\s+/).filter(w => w !== "").slice(0, 2).map(w => w[0].toUpperCase()).join("");
    }
    // Write: Mail's compose window with these addresses, or a group (Mail
    // asks Contacts for its members at send). Only on the user's press.
    function write(addresses: var): void {
        Quickshell.execDetached(["spectra-mail", "compose"].concat(addresses.reduce((all, a) => all.concat(["--to", a]), [])));
    }
    function writeGroup(id: string): void {
        Quickshell.execDetached(["spectra-mail", "compose", "--group", id]);
    }

    // A vCard birthday ("1990-03-14", "--03-14", "19900314") as "14 March 1990".
    function birthday(s: string): string {
        const m = (s ?? "").match(/^(\d{4}|--)-?(\d{2})-?(\d{2})/);
        if (!m)
            return s ?? "";
        const month = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][parseInt(m[2]) - 1] ?? m[2];
        return parseInt(m[3]) + " " + month + (m[1] !== "--" ? " " + m[1] : "");
    }

    // The list's heading letter of a name (accents dropped).
    function letter(name: string): string {
        const l = (name ?? "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").charAt(0).toUpperCase();
        return /[A-Z]/.test(l) ? l : "#";
    }
    // A name as shown: initials while sharing.
    function shown(name: string): string {
        return hidden ? initials(name) : name;
    }

    Connections {
        target: ContactsLink
        function onHello() {
            root.probeAt("hello");
            root.refresh();
        }
        function onChanged() {
            root.refresh();
        }
        function onReply(msg) {
            const cb = root.pending[msg.req];
            if (cb) {
                delete root.pending[msg.req];
                cb(msg);
            }
        }
    }
}
