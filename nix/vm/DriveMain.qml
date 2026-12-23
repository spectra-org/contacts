import Quickshell
import QtQuick
import "../../core"
import "../../modules/contacts"
import "contacts"

// Signs a CardDAV account in through the real window and logs what the
// window does (DRIVE lines): the page the accounts pane shows, the
// window's visibility and size, the sign-in's steps.
Scope {
    id: root

    property var view: null
    property var addForm: null
    property string lastPane: ""
    property int stepNo: 0
    readonly property string url: Quickshell.env("DRIVE_URL")
    readonly property string user: Quickshell.env("DRIVE_USER")
    readonly property string pass: Quickshell.env("DRIVE_PASS")

    function note(s: string): void {
        console.log("DRIVE " + Date.now() % 1000000 + " " + s);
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
    function fields(item: var, out: var): var {
        if (item.placeholder !== undefined && item.input !== undefined)
            out.push(item);
        for (const c of item.children)
            fields(c, out);
        return out;
    }

    ContactsWindow {
        id: win
        open: true
        onVisibleChanged: root.note("window visible " + visible)
        onWidthChanged: root.note("window width " + width)
        onHeightChanged: root.note("window height " + height)
    }

    Timer {
        interval: 5
        repeat: true
        running: true
        onTriggered: {
            const v = win.contentItem ? root.find(win.contentItem, i => i.accountsPage !== undefined) : null;
            root.view = v;
            const ap = v?.accountsPage;
            const l = ap ? root.find(ap, i => i.sourceComponent !== undefined && (i.sourceComponent === ap.add || i.sourceComponent === ap.detail)) : null;
            const sig = l ? (l.item?.toString().split("(")[0] ?? "none") : "-";
            if (sig !== root.lastPane) {
                root.note("pane " + root.lastPane + " -> " + sig);
                root.lastPane = sig;
            }
            if (ContactsAccounts.signin)
                if (root.lastSignin !== ContactsAccounts.signin.step) {
                    root.lastSignin = ContactsAccounts.signin.step;
                    root.note("signin step " + root.lastSignin);
                }
        }
    }
    property string lastSignin: ""

    Component.onCompleted: ContactsLink.autoStart = true
    readonly property bool linked: Contacts.connected
    onLinkedChanged: note("service connected " + linked)

    Timer {
        interval: 2000
        repeat: true
        running: true
        onTriggered: {
            const v = root.view;
            if (!v || !Contacts.connected)
                return;
            if (root.stepNo === 0) {
                root.note("open the accounts page");
                v.page = "accounts";
                root.stepNo = 1;
            } else if (root.stepNo === 1 && v.accountsPage) {
                v.accountsPage.pick("+");
                root.stepNo = 2;
            } else if (root.stepNo === 2) {
                const add = root.find(v.accountsPage, i => i.testStep !== undefined && i.formValues !== undefined);
                if (!add)
                    return;
                root.addForm = add;
                add.kind = "carddav";
                add.step = 2;
                const f = root.fields(add, []);
                root.note("fields " + f.length);
                f[0].text = root.url;
                f[1].text = "dav";
                f[2].text = root.user;
                f[3].text = root.pass;
                add.skipTest = true;
                root.stepNo = 3;
            } else if (root.stepNo === 3) {
                root.note("submit");
                root.addForm.next();
                root.stepNo = 4;
            }
        }
    }
}
