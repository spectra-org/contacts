import Quickshell
import QtQuick
import "shell/core"
import "shell/modules/contacts"
import "shell/designs/minimal"
import "shell/designs/minimal/contacts"
import "fake.js" as Fake

// Churn probe (GALLERY_ENTRY=signin-probe.qml render.sh), two runs:
// 1. the accounts page of a first run while the service's sign-in goes
//    checking, browser, done (the account appears with `done`): the pane
//    shows the add steps, then the account, and nothing in between;
// 2. the window's lists while the service syncs: pushes that change a count
//    or a status but no account, book or group must not make one row again
//    (a rebuilt row is a flicker).
ShellRoot {
    id: root

    property var log: []
    property string lastSig: ""
    property int rebuilt: 0
    property bool counting: false

    function note(s: string): void {
        log.push(s);
        console.log("GALLERY WROTE probe " + s);
    }
    function find(item: var, pred: var): var {
        if (pred(item))
            return item;
        for (const c of item.children) {
            const r = find(c, pred);
            if (r)
                return r;
        }
        return null;
    }
    function setInfo(extra: var): void {
        Contacts.fake = {
            info: Fake.info(extra),
            rows: [],
            groups: [],
            contacts: ({})
        };
    }
    // Every Repeater of the window: a row made after the first look is a rebuild.
    function watchRepeaters(): void {
        const rs = [];
        const walk = it => {
            if (it.itemAdded !== undefined && it.count !== undefined)
                rs.push(it);
            for (const c of it.children)
                walk(c);
        };
        walk(view.item);
        note("repeaters " + rs.length);
        for (const r of rs)
            r.itemAdded.connect(() => {
                if (root.counting)
                    root.rebuilt++;
            });
        counting = false;
    }
    function push(i: int): void {
        const info = Fake.info({
            contacts: 8 + (i % 2)
        });
        info.accounts[0].status = i % 2 === 0 ? "syncing" : "ok";
        Contacts.fake = {
            info: info,
            rows: Fake.rows,
            groups: Fake.groups,
            contacts: ({})
        };
        if (i === 0)
            Qt.callLater(() => root.counting = true);
        note("push " + i + " rebuilt so far " + rebuilt);
    }

    readonly property var added: Fake.info().accounts[0]
    readonly property string url: "https://cloud.example.org/login/v2/grant"
    readonly property var steps: [() => setInfo({
                accounts: [],
                signin: {
                    account: "me",
                    step: "checking"
                }
            }), () => setInfo({
                accounts: [],
                signin: {
                    account: "me",
                    step: "browser",
                    url: url
                }
            }), () => setInfo({
                accounts: [],
                contacts: 0,
                signin: {
                    account: "me",
                    step: "browser",
                    url: url
                }
            }), () => setInfo({
                accounts: [Object.assign({}, added, {
                        status: "syncing"
                    })],
                signin: {
                    account: "me",
                    step: "done"
                }
            }), () => {
            view.item.page = "";
            setInfo({});
        }, () => watchRepeaters(), () => push(0), () => push(1), () => push(2), () => push(3), () => push(4), () => push(5)]
    property int stepNo: 0

    Timer {
        interval: 4
        repeat: true
        running: true
        onTriggered: {
            const v = view.item;
            if (!v?.accountsPage || v.page !== "accounts")
                return;
            const ap = v.accountsPage;
            const l = root.find(ap, i => i.sourceComponent !== undefined && (i.sourceComponent === ap.add || i.sourceComponent === ap.detail));
            const sig = l ? (l.item?.toString().split("(")[0] ?? "none") : "noloader";
            if (sig !== root.lastSig) {
                root.note("pane " + root.lastSig + " -> " + sig);
                root.lastSig = sig;
            }
        }
    }
    Timer {
        id: seq
        interval: 700
        repeat: true
        onTriggered: {
            if (root.stepNo < root.steps.length) {
                root.steps[root.stepNo++]();
                return;
            }
            const panes = root.log.filter(s => s.startsWith("pane")).length;
            if (panes > 2)
                console.log("GALLERY FAIL signin churn: the pane's page changed " + panes + " times");
            if (root.rebuilt > 0)
                console.log("GALLERY FAIL signin churn: " + root.rebuilt + " rows made again by pushes that changed no account, book or group");
            Qt.quit();
        }
    }
    Component.onCompleted: {
        ThemeFile.fake = {
            style: "filled",
            font: "rubik"
        };
        setInfo({
            accounts: []
        });
        Qt.callLater(() => {
            view.item.page = "accounts";
            seq.start();
        });
    }

    FloatingWindow {
        implicitWidth: 1300
        implicitHeight: 860
        color: Theme.surface
        Loader {
            id: view
            width: 1200
            height: 760
            sourceComponent: ContactsView {}
        }
    }
}
