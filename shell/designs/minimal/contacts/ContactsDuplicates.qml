pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// DU1: every suggestion with Review and merge, and Not the same. While
// sharing: initials, nothing to press.
Item {
    id: root

    readonly property var why: ({
            email: "Same email",
            phone: "Same phone number",
            name: "Same name"
        })

    function books(cards: var): string {
        const names = cards.map(c => Contacts.books.find(b => b.key === c.book)?.name ?? c.book);
        const one = names.every(n => n === names[0]);
        return one ? (names.length === 2 ? "both in " : "all in ") + names[0] : [...new Set(names)].join(" and ");
    }

    Column {
        id: head
        x: Look.space.xl
        y: Look.space.lg
        spacing: Look.space.xs
        Label {
            role: "headline"
            text: "Duplicates"
        }
        Label {
            role: "label"
            color: Theme.outline
            text: ContactsMerge.suggestions.length === 0 ? "Nothing looks like a duplicate" : "Nothing changes until you merge"
        }
    }

    StyledFlickable {
        x: Look.space.xl
        y: head.y + head.height + Look.space.lg
        width: Math.min(760, parent.width - 2 * Look.space.xl)
        height: parent.height - y
        contentHeight: col.height + Look.space.xl
        clip: true

        Column {
            id: col
            width: parent.width
            spacing: Look.space.sm

            Repeater {
                model: ContactsMerge.suggestions
                delegate: Rectangle {
                    id: card
                    required property var modelData
                    readonly property var cards: modelData.cards ?? []
                    readonly property bool busy: ContactsMerge.pending !== null && modelData.ids.some(i => ContactsMerge.pending.ids.includes(i))
                    readonly property string error: ContactsMerge.failed !== null && modelData.ids.some(i => ContactsMerge.failed.ids.includes(i)) ? ContactsMerge.failed.text : ""

                    width: col.width
                    height: body.height + 2 * Look.space.md
                    radius: Look.radiusNormal
                    color: Theme.surfaceContainer

                    Column {
                        id: body
                        x: Look.space.lg
                        y: Look.space.md
                        width: parent.width - 2 * Look.space.lg
                        spacing: Look.space.sm

                        Item {
                            width: parent.width
                            height: Look.control.md
                            ContactsAvatar {
                                id: avatar
                                anchors.verticalCenter: parent.verticalCenter
                                name: card.cards[0]?.name ?? ""
                                photo: card.cards[0]?.photo ?? ""
                                size: Look.control.md
                            }
                            Column {
                                x: avatar.width + Look.space.md
                                width: actions.x - x - Look.space.md
                                anchors.verticalCenter: parent.verticalCenter
                                Label {
                                    width: parent.width
                                    elide: Text.ElideRight
                                    role: "title"
                                    text: card.cards.map(c => Contacts.shown(c.name)).join(" · ")
                                }
                                Label {
                                    width: parent.width
                                    elide: Text.ElideRight
                                    role: "label"
                                    color: Theme.outline
                                    text: card.modelData.reasons.map(r => root.why[r] ?? r).join(", ") + " · " + root.books(card.cards)
                                }
                            }
                            Row {
                                id: actions
                                anchors.right: parent.right
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: Look.space.sm
                                Button {
                                    text: card.busy ? "Merging…" : "Review and merge"
                                    size: "sm"
                                    enabled: !Contacts.hidden && ContactsMerge.pending === null
                                    onClicked: ContactsMerge.open(card.modelData.ids)
                                }
                                Button {
                                    text: "Not the same"
                                    kind: "tonal"
                                    size: "sm"
                                    enabled: !Contacts.hidden && !card.busy
                                    onClicked: ContactsMerge.notSame(card.modelData.ids)
                                }
                            }
                        }
                        Label {
                            visible: card.error !== ""
                            width: parent.width
                            role: "label"
                            color: Theme.error
                            wrapMode: Text.Wrap
                            text: card.error
                        }
                    }
                }
            }
        }
    }
}
