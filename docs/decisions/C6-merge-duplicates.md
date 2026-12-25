# C6 Finding and merging duplicate contacts
Status: proposed (nothing built but the detection core; the picks are yours) · Source: you (2026-12-25: "maybe some merging of same contacts functionality like google contacts has would be nice too") + inferred (everything below).

**Elsewhere:** Google Contacts has Merge & fix: a list of suggestions, Merge or Merge all, and merging several picked contacts by hand; not across accounts ([help](https://support.google.com/contacts/answer/7078226)). iOS offers Duplicates Found for cards with the same first and last name ([guide](https://support.apple.com/guide/iphone/merge-or-hide-duplicate-contacts-iph2ab28320d/ios)). Nextcloud's web app merges two picked cards side by side: one value by radio, lists by checkbox, groups of both ([manual](https://docs.nextcloud.com/server/stable/user_manual/en/groupware/contacts.html)).

**Proposal:**
- **Detection is automatic** (built: `domain/duplicates.rs`): the same email (any case); the same number with compatible names (one's words within the other's, so a family's landline does not count); the same name (any order, accents folded; a one-word name only when a card has no address and no number). No region is needed: a number without a country code matches the same number with any one. Across all writable books and accounts; group cards and read-only cards take no part. No fuzzy names.
- **Merging is your press, never automatic.** The kept card (its UID and book) is the one with more on it, then the newer `REV`. Lists (emails, phones, addresses, links, related, groups) are the union, the same value once; single values (name, job, birthday, picture) default to the kept card's unless empty, and you choose where they differ (MG1, MG2); notes are joined; unknown and `X-` properties of both stay; the other card's lines are rewritten in the kept card's vCard version. Group cards naming the removed UID are rewritten to the kept one.
- **Order of writes:** the kept card (If-Match), the group cards, then the delete of the other (If-Match). A refusal stops there: both cards remain, the message says so, and merging again adds nothing twice.
- **Undo U1:** the service waits 6 s before writing; Undo cancels. It quits or loses the server meanwhile: nothing changed.
- **Not the same:** remembered by the two UIDs in `<state>/spectra/contacts/not-duplicates.json`, never on the server. `duplicates = false` in the config turns suggestions off.

**Looks** (`../designs/mockups/ContactsMerge.dc.html`):
- Where: **DU1** a Duplicates row in the sidebar, only while there are some, with a review page (recommended: all at once, quiet when clean); DU2 a banner on the contact; DU3 a banner over the list.
- The merge: **MG1** one card showing the result, choices only where the two differ (recommended); MG2 two columns; MG3 one press with the defaults.

**Flaws:**
- A shared address (a family's, a company's `info@`) is suggested, and chains can join several people into one suggestion: the dialog must allow leaving a card out.
- Without a country code two countries' numbers can look alike; a nickname with a shared number ("Bob", "Robert") is missed.
- Two writes are not one: a failure between them leaves both cards until you merge again.
- After the 6 s there is no undo, and the removed card is gone from the server.
- A card in a read-only book is never offered.

**Open (yours):**
- DU1, DU2 or DU3; MG1, MG2 or MG3.
- Across address books and accounts (recommended; the card ends in the kept one's book), or only within one book?
- A Merge all button (not proposed: see the first flaw)?
- Keep the two original cards on this machine for 30 days, so a merge can be restored later?
- Merging two cards you pick yourself ("Merge with…" on a contact), with the first build or later?
