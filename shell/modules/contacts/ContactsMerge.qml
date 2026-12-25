pragma Singleton

import Quickshell
import QtQuick

// Duplicates (C6): the suggestions, the merge being looked at and the one
// waiting out its undo window. A gallery gives `Contacts.fake.duplicates`
// and `.preview`.
Singleton {
    id: root

    property var suggestions: []
    // The dialog: open while `ids` has cards.
    property var ids: []
    property var preview: null
    // Field key → the card whose value is taken; item key → left out.
    property var choices: ({})
    property var dropped: ({})
    property string error: ""
    // {req, ids, name} while a merge can still be undone or is written.
    property var pending: null
    // {ids, text} of the last refused merge or "not the same".
    property var failed: null

    function explain(e: string): string {
        return ({
                conflict: "Someone changed one of these meanwhile; both were kept. Look again and merge.",
                read_only: "One of these is in a read-only address book.",
                offline: "The server can't be reached; nothing was merged.",
                not_found: "One of these is gone already.",
                store: "The originals couldn't be kept on this computer; nothing was merged."
            })[e] ?? "Not merged (" + e + ").";
    }

    function refresh(): void {
        if (Contacts.fake !== null) {
            suggestions = Contacts.fake.duplicates ?? [];
            return;
        }
        Contacts.request("duplicates", {}, m => {
            const items = m.items ?? [];
            if (JSON.stringify(items) !== JSON.stringify(root.suggestions))
                root.suggestions = items;
        });
    }

    function open(cards: var): void {
        ids = cards.slice();
        preview = null;
        choices = ({});
        dropped = ({});
        error = "";
        if (Contacts.fake !== null) {
            preview = Contacts.fake.preview ?? null;
            return;
        }
        const asked = JSON.stringify(ids);
        Contacts.request("merge_preview", {
            ids: ids
        }, m => {
            if (JSON.stringify(root.ids) !== asked)
                return;
            root.preview = m.preview ?? null;
            if (!root.preview)
                root.error = root.explain(m.error ?? "error");
        });
    }

    function close(): void {
        ids = [];
        preview = null;
    }

    function choose(field: string, card: string): void {
        choices = Object.assign({}, choices, {
            [field]: card
        });
    }

    function toggle(item: string): void {
        dropped = Object.assign({}, dropped, {
            [item]: !dropped[item]
        });
    }

    function merge(): void {
        if (!preview || pending)
            return;
        const cards = preview.cards.map(c => c.id);
        const fields = {
            ids: cards,
            etags: preview.cards.map(c => c.etag),
            choices: {
                fields: choices,
                drop: Object.keys(dropped).filter(k => dropped[k])
            }
        };
        const name = preview.fields.find(f => f.key === "name")?.options.find(o => o.from === choices.name)?.value ?? preview.name;
        failed = null;
        close();
        const req = Contacts.request("merge", fields, m => {
            root.pending = null;
            if (!m.ok)
                root.failed = {
                    ids: cards,
                    text: root.explain(m.error ?? "error")
                };
        });
        pending = {
            req: req,
            ids: cards,
            name: name
        };
    }

    function undo(): void {
        const p = pending;
        if (!p)
            return;
        Contacts.request("undo_merge", {
            merge: p.req
        }, m => {
            // Too late: the merge's own answer follows.
            if (m.ok && root.pending?.req === p.req) {
                Contacts.forget(p.req);
                root.pending = null;
            }
        });
    }

    function notSame(cards: var): void {
        failed = null;
        Contacts.request("not_same", {
            ids: cards
        }, m => {
            if (!m.ok)
                root.failed = {
                    ids: cards,
                    text: root.explain(m.error ?? "error")
                };
        });
    }

    Connections {
        target: ContactsLink
        function onHello() {
            root.refresh();
        }
        function onChanged() {
            root.refresh();
        }
    }
    Connections {
        target: Contacts
        function onFakeChanged() {
            root.refresh();
        }
        function onHiddenChanged() {
            if (Contacts.hidden)
                root.close();
        }
    }
    Component.onCompleted: refresh()
}
