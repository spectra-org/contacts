pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/contacts"
import "../../accounts"
import "../.."
import ".."

// The contacts window's accounts page: the accounts on the left, the selected
// one's detail or the add / sign-in steps on the right.
AccountsPage {
    id: root

    provider: ContactsAccounts
    addHint: "Nextcloud, CardDAV"
    backSize: "md"
    listWidth: 240
    narrowAt: 600

    detail: Component {
        ContactsAccountDetail {
            account: root.account
            onSignInAgain: root.again = root.account?.name ?? ""
        }
    }
    add: Component {
        ContactsAccountAdd {
            again: root.again !== "" ? ContactsAccounts.find(root.again) : null
            onFinished: name => root.finished(name)
            onCancelled: root.cancelled()
        }
    }
}
