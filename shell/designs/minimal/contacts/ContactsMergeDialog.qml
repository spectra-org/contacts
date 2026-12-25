pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../../../modules/contacts"
import "../blocks"
import ".."

// MG1: the card a merge would give. A choice only where the cards differ;
// lists are kept from all, each value can be left out; a card can be left
// out of a suggestion of three or more.
Rectangle {
    id: root

    readonly property var p: ContactsMerge.preview
    readonly property string keptBook: {
        const card = (p?.cards ?? []).find(c => c.id === p.keep);
        return Contacts.books.find(b => b.key === card?.book)?.name ?? card?.book ?? "";
    }

    color: Qt.alpha(Theme.scrim, 0.5)

    function book(id: string): string {
        const card = (p?.cards ?? []).find(c => c.id === id);
        return Contacts.books.find(b => b.key === card?.book)?.name ?? card?.book ?? "";
    }
    function from(ids: var): string {
        return ids.length === p.cards.length ? (ids.length === 2 ? "both" : "all") : ids.map(i => root.book(i)).join(", ");
    }

    // Clicks outside close; nothing below gets them.
    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onClicked: ContactsMerge.close()
        onWheel: e => e.accepted = true
    }

    component Head: Label {
        topPadding: Look.space.sm
        role: "caption"
        color: Theme.outline
        font.capitalization: Font.AllUppercase
    }

    Rectangle {
        anchors.centerIn: parent
        width: Math.min(520, parent.width - 2 * Look.space.xl)
        height: Math.min(col.height + buttons.height + 3 * Look.space.xl, parent.height - 2 * Look.space.xl)
        radius: Look.radiusNormal
        color: Theme.surface
        border.width: 1
        border.color: Theme.outlineVariant

        MouseArea {
            anchors.fill: parent
        }

        StyledFlickable {
            x: Look.space.xl
            y: Look.space.xl
            width: parent.width - 2 * Look.space.xl
            height: parent.height - buttons.height - 3 * Look.space.xl
            contentHeight: col.height
            clip: true

            Column {
                id: col
                width: parent.width
                spacing: Look.space.xs

                Label {
                    visible: ContactsMerge.error !== ""
                    width: parent.width
                    role: "label"
                    color: Theme.error
                    wrapMode: Text.Wrap
                    text: ContactsMerge.error
                }
                Label {
                    visible: !root.p && ContactsMerge.error === ""
                    role: "body"
                    text: "Looking…"
                }
                Item {
                    visible: root.p !== null
                    width: parent.width
                    height: 56
                    ContactsAvatar {
                        name: root.p?.name ?? ""
                        photo: (root.p?.cards ?? []).find(c => c.id === (ContactsMerge.choices.photo ?? root.p.keep))?.photo ?? ""
                        size: 56
                    }
                    Column {
                        x: 56 + Look.space.lg
                        anchors.verticalCenter: parent.verticalCenter
                        Label {
                            role: "headline"
                            text: root.p?.name ?? ""
                        }
                        Label {
                            role: "label"
                            color: Theme.outline
                            text: (root.p?.cards.length ?? 0) + " cards become 1 · kept in " + root.keptBook
                        }
                    }
                }
                Flow {
                    visible: (root.p?.cards.length ?? 0) > 2
                    width: parent.width
                    spacing: Look.space.xs
                    Repeater {
                        model: root.p?.cards ?? []
                        Button {
                            required property var modelData
                            size: "sm"
                            kind: "tonal"
                            icon: "close"
                            text: "Leave out " + modelData.name + " (" + root.book(modelData.id) + ")"
                            onClicked: ContactsMerge.open(ContactsMerge.ids.filter(i => i !== modelData.id))
                        }
                    }
                }
                Repeater {
                    model: root.p?.fields ?? []
                    Column {
                        id: field
                        required property var modelData
                        readonly property string taken: ContactsMerge.choices[modelData.key] ?? modelData.chosen
                        width: col.width
                        Head {
                            text: field.modelData.label
                        }
                        Row {
                            visible: field.modelData.key === "photo"
                            spacing: Look.space.md
                            Repeater {
                                model: field.modelData.key === "photo" ? field.modelData.options : []
                                Rectangle {
                                    id: picture
                                    required property var modelData
                                    width: 56
                                    height: 56
                                    radius: 28
                                    color: "transparent"
                                    border.width: 2
                                    border.color: field.taken === modelData.from ? Theme.primary : "transparent"
                                    ContactsAvatar {
                                        anchors.centerIn: parent
                                        name: root.p.name
                                        photo: picture.modelData.value
                                        size: 48
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: ContactsMerge.choose("photo", picture.modelData.from)
                                    }
                                }
                            }
                        }
                        Repeater {
                            model: field.modelData.key === "photo" ? [] : field.modelData.options
                            ContactsMergeChoice {
                                required property var modelData
                                width: field.width
                                radio: true
                                on: field.taken === modelData.from
                                value: modelData.value
                                from: root.book(modelData.from)
                                onClicked: ContactsMerge.choose(field.modelData.key, modelData.from)
                            }
                        }
                    }
                }
                Head {
                    visible: (root.p?.items.length ?? 0) > 0
                    text: "Kept from all of them"
                }
                Repeater {
                    model: root.p?.items ?? []
                    ContactsMergeChoice {
                        required property var modelData
                        width: col.width
                        on: !ContactsMerge.dropped[modelData.key]
                        value: modelData.label === "Group" ? "Group: " + modelData.value : modelData.value
                        from: root.from(modelData.from)
                        onClicked: ContactsMerge.toggle(modelData.key)
                    }
                }
                Label {
                    visible: root.p !== null
                    width: parent.width
                    topPadding: Look.space.sm
                    role: "label"
                    color: Theme.outline
                    wrapMode: Text.Wrap
                    text: "Notes are joined; fields Contacts doesn't show are kept too."
                }
            }
        }

        Row {
            id: buttons
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.margins: Look.space.xl
            spacing: Look.space.sm
            Button {
                text: "Cancel"
                kind: "tonal"
                size: "sm"
                onClicked: ContactsMerge.close()
            }
            Button {
                text: "Merge"
                size: "sm"
                enabled: root.p !== null && ContactsMerge.pending === null
                onClicked: ContactsMerge.merge()
            }
        }
    }
}
