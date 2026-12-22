# Designs

Contacts' mockups. `mockups/*.dc.html` are static HTML at real scale (open one in any browser; fonts load from Google Fonts), `mockups/canvas.json` their index (boards, order, pages), as in [the shell's `docs/designs`](https://github.com/spectra-org/shell/tree/master/docs/designs). Catppuccin Macchiato, sizes from the kit's `Look.qml` only; every name, address and number in them is made up. Accounts in all boards: Nextcloud (the shared account, blue) and Radicale (plain CardDAV, teal).

| Page | Boards | What | Decision |
| --- | --- | --- | --- |
| Contacts | ContactsWindow | The window (1280 × 800): **CW1** three panes like Mail, sidebar with address books and groups (recommended; a contact, a group with Write to group, edit in place), CW2 filter chips over two panes, CW3 one narrow column (560 × 800). **Picked (you, 2026-12-22): CW1** | [C1](../decisions/C1-contacts-app.md) |
| Contacts | ContactsCompose | Mail's compose window (MC2) with a group recipient: the completion (groups first), CG1 expand into chips at once, CG2 one chip expanded at send, **CG3** a chip that unfolds in place (recommended); Send as Bcc, members without email named. Mirrored into mail's mockups when Mail builds it. **Picked: CG3**, groups to Bcc by default (Mail's `[compose] group_bcc`) | [C1](../decisions/C1-contacts-app.md) |
| Contacts | ContactsAccounts | Adding an account when the shared Nextcloud account exists: **CA1** the kit's steps with "Use your Nextcloud account" first (recommended), CA2 a one-press card. **Picked: CA1**; the shared account is taken by itself like Calendar, CA1 for the rest | [C1](../decisions/C1-contacts-app.md) |
