pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/contacts"
import "../../../../modules/accounts/accounts.js" as Accounts
import "../../blocks"
import "../../accounts"
import "../.."
import ".."

// The selected contacts account on the accounts kit's frame: its problem
// first with the fix (Sign in, Sign in again, Try again), the sync (Sync
// now), server and sign-in (a config account's locked: change them
// there), its contacts, Test connection, then Sign in, Sign out or Remove.
// Open in browser in the header (its web contacts). One using the shared
// Nextcloud account (174 NA2) signs in and out there: "Remove from
// Contacts" (the account and the other apps stay signed in) and "Manage
// account" instead of Sign out.
//   account: a `state.contacts.accounts` entry (ContactsAccounts.list)
//   signInAgain(): the sign-in steps for it
Item {
    id: root

    property var account: null
    readonly property var e: account ?? ({})
    readonly property bool usesShared: (e.shared ?? "") !== ""
    readonly property var line: ContactsAccounts.stateOf(e)
    readonly property bool managed: e.source === "config"
    readonly property bool signIn: ContactsAccounts.needsSignIn(e)
    readonly property bool syncing: e.status === "syncing"
    readonly property var books: (e.books ?? []).filter(b => b.enabled !== false).map(b => b.name + " (" + b.contacts + ")")
    readonly property var hiddenBooks: (e.books ?? []).filter(b => b.enabled === false).map(b => b.name)
    readonly property bool sharedGone: usesShared && ContactsAccounts.sharedOf(e) === null

    signal signInAgain

    AccountDetailFrame {
        id: frame
        anchors.fill: parent
        account: root.account
        // A shared one has its own buttons (below) instead of the frame's.
        actionsShown: !root.usesShared
        icon: ContactsAccounts.kindIcon(root.e.kind ?? "")
        tertiary: ContactsAccounts.kindTertiary(root.e.kind ?? "")
        subtitle: ContactsAccounts.kindName(root.e.kind ?? "") + (root.usesShared ? " · " + Accounts.sharedNote(root.e, "Nextcloud") : root.e.host ? " · " + root.e.host : "")
        webShown: (root.e.web_url ?? "") !== ""
        webName: "Open the contacts in the browser"
        onOpenWeb: ContactsAccounts.openWeb(root.e)

        problem: root.sharedGone || root.e.enabled !== false && (root.signIn || root.e.status === "error" || root.e.status === "offline")
        offline: root.e.status === "offline" && !root.signIn
        problemText: root.sharedGone ? "Your Nextcloud account was signed out everywhere. Sign it in again in its app, or remove it here and add Contacts' own sign-in." : root.signIn ? (root.e.login === "needed" ? "Sign in needed: this account has no password here yet." : root.usesShared ? "The server refused your Nextcloud account's app password. Sign in again: every app using it is signed in again." : "The server refused the stored password. Sign in again.") : frame.offline ? "Offline: the server can't be reached. The cached contacts are shown; it is tried again by itself." : root.line.text + ". The cached contacts are shown."
        fixIcon: root.sharedGone ? "delete" : root.signIn ? "login" : "refresh"
        fixText: root.sharedGone ? "Remove from Contacts" : root.signIn ? (root.e.login === "needed" ? "Sign in" : "Sign in again") : "Try again"
        onFix: root.sharedGone ? ContactsAccounts.remove(root.e.name) : root.signIn ? root.signInAgain() : ContactsAccounts.syncAll()
        onSignInAgain: root.signInAgain()

        checking: ContactsAccounts.check?.step === "checking"
        checkLine: ContactsAccounts.check?.account === root.e.name ? ContactsAccounts.checkLine(ContactsAccounts.check, root.e.kind ?? "") : null
        onTest: ContactsAccounts.testAccount(root.e.name)
        onSignOut: ContactsAccounts.logout(root.e.name)
        onRemove: ContactsAccounts.remove(root.e.name)

        AccountSyncRow {
            width: parent.width
            syncing: root.syncing
            text: root.syncing ? "Syncing…" : root.e.last_sync ? "Synced " + ContactsAccounts.ago(root.e.last_sync) : "Not synced yet"
            showButton: root.e.enabled !== false && !root.syncing
            onSyncNow: ContactsAccounts.syncAll()
        }

        AccountFacts {
            width: parent.width
            keyWidth: 96
            facts: [["Server", root.e.url || (root.sharedGone ? "none: the shared account is gone" : "hidden while sharing"), root.managed], ["Sign-in", ContactsAccounts.authText(root.e), root.managed && root.e.auth === "file"], ["Address books", (root.books.length > 0 ? root.books.join(", ") : "none yet") + (root.hiddenBooks.length > 0 ? " · hidden by the config: " + root.hiddenBooks.join(", ") : "")], ["From", !root.managed ? (root.e.adopted ? "Kept in the app (moved from the config)" : "Added in the app") : "Managed by " + (root.e.managed_by || "the config") + " (server and user: change them there)", root.managed]]
        }

        // One using the shared account: what Remove does, and its buttons.
        Label {
            visible: root.usesShared && !root.sharedGone
            width: parent.width
            role: "bodySmall"
            wrapMode: Text.Wrap
            color: Theme.onSurfaceVariant
            text: "Removing it here stops Contacts using it; your Nextcloud account and the other apps stay signed in."
        }
        Row {
            visible: root.usesShared && !root.sharedGone
            spacing: Look.space.sm

            Button {
                kind: "tonal"
                size: "sm"
                icon: "delete"
                text: "Remove from Contacts"
                onClicked: ContactsAccounts.remove(root.e.name)
            }
            Button {
                kind: "tonal"
                size: "sm"
                icon: "open_in_new"
                text: "Manage account"
                onClicked: ContactsAccounts.manageShared(root.e)
            }
        }
    }
}
