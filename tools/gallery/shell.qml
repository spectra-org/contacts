import Quickshell
import QtQuick
import "shell/core"
import "shell/modules/contacts"
import "shell/designs/minimal"
import "shell/designs/minimal/contacts"
import "fake.js" as Fake

// The Contacts window off-screen with fake data (render.sh): CW1's states
// (a contact, a group, the editor, sharing, no account, the accounts
// page), each written as a PNG.
ShellRoot {
    id: root

    readonly property string out: Quickshell.env("GALLERY_OUT") || "."
    readonly property string style: Quickshell.env("GALLERY_STYLE") || "filled"
    readonly property var all: ["ContactsWindow", "ContactsOneSource", "ContactsGroup", "ContactsEdit", "ContactsEditMore", "ContactsEditEnd", "ContactsNew", "ContactsSharing", "ContactsEmpty", "ContactsDuplicates", "ContactsMerge", "ContactsMerging", "ContactsMergeRefused", "ContactsAccounts", "ContactsAccountAdd", "ContactsWindowControls", "ContactsEditControls", "ContactsAccountsControls"]
    readonly property var pages: {
        const want = (Quickshell.env("GALLERY_PAGES") || "").split(",").filter(p => p !== "");
        return want.length === 0 ? all : want;
    }
    property int index: -1

    // The fake photos (drawn, tools/gallery/photos) as the service's thumbnail paths.
    function photo(id: string): string {
        const n = id.split("/").pop().replace(".vcf", "");
        return ["ana", "maya", "tomas"].includes(n) ? Qt.resolvedUrl("photos/" + n + ".svg").toString().replace("file://", "") : "";
    }
    function data(info: var, rows: var): var {
        return {
            info: info,
            rows: rows.map(r => Object.assign({}, r, {
                    photo: photo(r.id)
                })),
            groups: Fake.groups,
            contacts: {
                "cloud/contacts/maya.vcf": Object.assign({}, Fake.maya, {
                    photo: photo(Fake.maya.id),
                    has_photo: photo(Fake.maya.id) !== ""
                })
            }
        };
    }

    // A page named ...Controls is the base page in a window without the
    // desktop's title bar (179 WC1): its own buttons.
    function setUp(page: string): void {
        const own = page.endsWith("Controls");
        const name = own ? page.slice(0, -8) : page;
        host.ownControls = own;
        host.frameless = own;
        const v = view.item;
        v.page = "";
        v.editing = false;
        ContactsMerge.close();
        ContactsMerge.pending = null;
        ContactsMerge.failed = null;
        Contacts.filter = "all";
        Contacts.selected = "";
        let d = data(Fake.info(), Fake.rows);
        switch (name) {
        case "ContactsWindow":
            Contacts.selected = "cloud/contacts/maya.vcf";
            break;
        case "ContactsOneSource":
            Contacts.selected = "cloud/contacts/maya.vcf";
            d = data(Fake.info({
                accounts: Fake.info().accounts.slice(0, 1)
            }), Fake.rows);
            break;
        case "ContactsGroup":
            Contacts.filter = "group:cat:cloud/contacts:Family";
            d = data(Fake.info(), Fake.rows.filter(r => Fake.family.includes(r.id)));
            break;
        case "ContactsEdit":
        case "ContactsEditMore":
        case "ContactsEditEnd":
            Contacts.selected = "cloud/contacts/maya.vcf";
            break;
        case "ContactsSharing":
            Contacts.selected = "cloud/contacts/maya.vcf";
            d = data(Fake.info({
                sharing: true,
                private: "initials"
            }), Fake.rows);
            break;
        case "ContactsEmpty":
            d = data(Fake.info({
                accounts: [],
                contacts: 0,
                groups: 0
            }), []);
            d.groups = [];
            break;
        case "ContactsDuplicates":
        case "ContactsMerge":
        case "ContactsMergeRefused":
            v.page = "duplicates";
            break;
        case "ContactsMerging":
            Contacts.selected = "cloud/contacts/maya.vcf";
            break;
        case "ContactsAccounts":
        case "ContactsAccountAdd":
            v.page = "accounts";
            break;
        }
        d.info.duplicates = 3;
        d.duplicates = Fake.duplicates;
        d.preview = Fake.preview;
        Contacts.fake = d;
        Contacts.refresh();
        if (name === "ContactsMerge")
            ContactsMerge.open(Fake.duplicates[0].ids);
        if (name === "ContactsMerging")
            ContactsMerge.pending = {
                req: "",
                ids: Fake.duplicates[0].ids,
                name: "Maya Lindqvist"
            };
        if (name === "ContactsMergeRefused")
            ContactsMerge.failed = {
                ids: Fake.duplicates[0].ids,
                text: ContactsMerge.explain("conflict")
            };
        if (name.startsWith("ContactsEdit"))
            v.edit();
        if (name === "ContactsEditMore" || name === "ContactsEditEnd") {
            scroll.to = name === "ContactsEditEnd" ? 1 : 0.55;
            scroll.restart();
        }
        if (name === "ContactsNew")
            v.newContact();
        if (name === "ContactsAccountAdd")
            Qt.callLater(() => v.accountsPage.pick("+"));
    }

    function next(): void {
        index += 1;
        if (index >= pages.length) {
            Qt.quit();
            return;
        }
        setUp(pages[index]);
        grab.restart();
    }

    Component.onCompleted: {
        ThemeFile.fake = {
            style: root.style,
            font: "rubik"
        };
        ContactsAccounts.sharedFake = [
            {
                name: "nextcloud",
                kind: "nextcloud",
                url: "https://cloud.example.org",
                user: "me",
                display_name: "Me"
            }
        ];
        Qt.callLater(root.next);
    }

    FloatingWindow {
        id: host
        property bool ownControls: false
        property bool frameless: false
        implicitWidth: 1300
        implicitHeight: 860
        color: Theme.surface

        Rectangle {
            id: win
            width: 1200
            height: 760
            color: Theme.surface
            Loader {
                id: view
                anchors.fill: parent
                sourceComponent: ContactsView {}
            }
        }
        // Once the editor is laid out.
        Timer {
            id: scroll
            property real to: 0
            interval: 500
            onTriggered: {
                const f = view.item.editor.flick;
                f.contentY = Math.max(0, f.contentHeight - f.height) * to;
            }
        }
        Timer {
            id: grab
            interval: 900
            onTriggered: {
                const path = root.out + "/" + root.pages[root.index] + "-" + root.style + ".png";
                win.grabToImage(r => {
                    r.saveToFile(path);
                    console.log("GALLERY WROTE " + path);
                    root.next();
                });
            }
        }
    }
}
