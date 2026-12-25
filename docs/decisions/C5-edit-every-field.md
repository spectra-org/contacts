# C5 Everything shown can be edited; a save writes only what changed
Status: accepted (you, 2026-12-25: "if you find any more gapps like that let them be fixed too") · Source: you (the gaps) + inferred (everything below).

**Decision (inferred):**
- **A save writes only what the user changed.** An untouched line stays byte for byte; a changed one keeps its group and other parameters (`src` says which line it was). Fields a client leaves out (`Option`) are not touched.
- **Editable:** prefix, middle, suffix, nickname, department, role, websites, chat (`IMPP`), related names, anniversary, address parts, labels (free text) and the preferred mark, a many-line note, groups, the address book (a move: the new card first, then the old one deleted), delete; groups can be renamed and deleted.
- **`FN` follows the name** only when the name changes; a card with `FN` alone shows it as the first name.
- **An edit carries the card's ETag as opened:** changed meanwhile is a `conflict`.
- Look EF1: one scrolling form, a label field beside each line.

**Flaws:**
- Dates are typed as `YYYY-MM-DD` / `--MM-DD`; no picker.
- Related cards linked by UID are kept but not shown.
- A move leaves group cards in the old book naming the contact (they still resolve).
- Group changes are saved after the contact, one by one: a refusal leaves the contact saved.

**Open:** EF1 or EF2; custom (`X-`) fields, gender, language, key.
