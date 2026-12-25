.pragma library

// The gallery's fake contacts: the mockups' people (every name, address
// and number made up), the Family group as Nextcloud keeps it.

const book = "cloud/contacts";
function row(file, name, email, phone) {
    return {
        id: book + "/" + file,
        name: name,
        email: email,
        phone: phone ?? "",
        book: book,
        org: ""
    };
}
const rows = [row("ana.vcf", "Ana Weiss", "ana.weiss@example.org"), row("ben.vcf", "Ben Okafor", "ben@okafor.example"), row("clara.vcf", "Clara Ortiz", "clara.ortiz@example.net"), row("elif.vcf", "Elif Demir", "elif.demir@example.com"), row("leo.vcf", "Leo Fischer", "leo.fischer@example.org"), row("maya.vcf", "Maya Lindqvist", "maya.lindqvist@example.net"), row("oma.vcf", "Oma Lindqvist", "", "+46 8 555 014 22"), row("tomas.vcf", "Tomás Rivera", "tomas.rivera@example.com")];
const family = ["ana", "clara", "maya", "oma", "tomas"].map(n => book + "/" + n + ".vcf");
const groups = [
    {
        id: "cat:" + book + ":Board games",
        name: "Board games",
        book: book,
        source: "kind",
        members: ["ben", "elif", "leo", "maya"].map(n => book + "/" + n + ".vcf"),
        with_email: 4,
        writable: true
    },
    {
        id: "cat:" + book + ":Family",
        name: "Family",
        book: book,
        source: "categories",
        members: family,
        with_email: 4,
        writable: true
    },
    {
        id: "cloud/contacts/run.vcf",
        name: "Riverside Runners",
        book: book,
        source: "apple",
        members: [book + "/clara.vcf", book + "/leo.vcf", book + "/tomas.vcf"],
        with_email: 3,
        writable: true
    }
];
const maya = {
    id: book + "/maya.vcf",
    book: book,
    uid: "maya",
    name: "Maya Lindqvist",
    given: "Maya",
    family: "Lindqvist",
    org: "Northwind",
    title: "Product designer",
    emails: [
        {
            value: "maya.lindqvist@example.net",
            kinds: ["home"],
            pref: true
        },
        {
            value: "maya@northwind.example",
            kinds: ["work"],
            pref: false
        }
    ],
    phones: [
        {
            value: "+46 70 555 01 93",
            kinds: ["cell"],
            pref: false
        }
    ],
    addresses: [
        {
            value: "Ringvägen 12, 118 60 Stockholm",
            parts: ["", "", "Ringvägen 12", "Stockholm", "", "118 60", ""],
            kinds: ["home"],
            pref: false
        }
    ],
    urls: [
        {
            value: "https://lindqvist.example",
            kinds: ["home"],
            pref: false
        }
    ],
    impps: [],
    related: [
        {
            value: "Oma Lindqvist",
            kinds: ["parent"],
            pref: false
        }
    ],
    nickname: "Mai",
    birthday: "--03-14",
    note: "Allergic to peanuts.\nPrefers tea.",
    groups: ["cat:" + book + ":Family", "cat:" + book + ":Board games"],
    writable: true
};
function info(extra) {
    return Object.assign({
        enable: true,
        sharing: false,
        private: "none",
        contacts: 8,
        groups: 3,
        accounts: [
            {
                name: "me",
                status: "ok",
                kind: "nextcloud",
                auth: "shared",
                shared: "nextcloud",
                source: "app",
                login: "ok",
                host: "cloud.example.org",
                url: "https://cloud.example.org/remote.php/dav",
                last_sync: 1795176000,
                locked: [],
                books: [
                    {
                        key: book,
                        account: "me",
                        id: "contacts",
                        name: "Contacts",
                        contacts: 8,
                        groups: 3,
                        writable: true,
                        enabled: true
                    },
                    {
                        key: "me/z-app-generated--contactsinteraction--recent",
                        account: "me",
                        id: "z-app-generated--contactsinteraction--recent",
                        name: "Recently contacted",
                        writable: false,
                        enabled: false
                    },
                    {
                        key: "me/z-server-generated--system",
                        account: "me",
                        id: "z-server-generated--system",
                        name: "Accounts",
                        writable: false,
                        enabled: false
                    }
                ]
            },
            {
                name: "radicale",
                status: "ok",
                kind: "carddav",
                auth: "password",
                source: "app",
                login: "ok",
                host: "127.0.0.1",
                url: "http://127.0.0.1:5232/",
                last_sync: 1795176000,
                locked: [],
                books: [
                    {
                        key: "radicale/work",
                        account: "radicale",
                        id: "work",
                        name: "Work",
                        contacts: 0,
                        groups: 0,
                        writable: true,
                        enabled: true
                    }
                ]
            }
        ]
    }, extra ?? {});
}
function card(file, name, key) {
    return {
        id: (key || book) + "/" + file,
        name: name,
        book: key || book,
        photo: "",
        etag: '"1"'
    };
}
const duplicates = [
    {
        ids: [book + "/maya.vcf", book + "/maya-l.vcf"],
        reasons: ["email"],
        cards: [card("maya.vcf", "Maya Lindqvist"), card("maya-l.vcf", "Maya L.")]
    },
    {
        ids: [book + "/tomas.vcf", book + "/rivera.vcf"],
        reasons: ["name"],
        cards: [card("tomas.vcf", "Tomás Rivera"), card("rivera.vcf", "Rivera Tomas")]
    },
    {
        ids: [book + "/hannah.vcf", book + "/h.vcf"],
        reasons: ["phone"],
        cards: [card("hannah.vcf", "Hannah Cole"), card("h.vcf", "Hannah")]
    }
];
const preview = {
    keep: book + "/maya.vcf",
    name: "Maya Lindqvist",
    cards: duplicates[0].cards,
    fields: [
        {
            key: "name",
            label: "Name",
            chosen: book + "/maya.vcf",
            options: [
                {
                    from: book + "/maya.vcf",
                    value: "Maya Lindqvist"
                },
                {
                    from: book + "/maya-l.vcf",
                    value: "Maya L."
                }
            ]
        },
        {
            key: "title",
            label: "Job title",
            chosen: book + "/maya.vcf",
            options: [
                {
                    from: book + "/maya.vcf",
                    value: "Product designer"
                },
                {
                    from: book + "/maya-l.vcf",
                    value: "Designer"
                }
            ]
        }
    ],
    items: [["EMAIL", "Email", "maya.lindqvist@example.net", 2], ["EMAIL", "Email", "maya@northwind.example", 1], ["TEL", "Phone", "+46 70 555 01 93", 2], ["CATEGORIES", "Group", "Family", 1]].map(i => ({
                key: i[0] + ":" + i[2],
                label: i[1],
                value: i[2],
                from: duplicates[0].ids.slice(0, i[3])
            }))
};
