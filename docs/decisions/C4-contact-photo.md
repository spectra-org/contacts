# C4: the contact's picture is editable

Status: accepted (you: "i cant edit some fields, most importantly the picture"); the look (PE1) inferred.

## Decision
- The editor sets, replaces and removes the picture (PE1, `../designs/mockups/ContactsPhoto.dc.html`): press the avatar, "Add/Change photo", or drop an image; written with Save, like every field. (you; the look inferred)
- The file comes from the desktop's chooser (the kit's `spectra-portal`, as Mail), Qt's own dialog without one. (inferred)
- The service reads it, turns it upright (EXIF), cuts the middle square, scales to at most 512 px and compresses to JPEG under 90 KB; transparency becomes white. The original is never uploaded. (inferred)
- Written in the card's version: `data:` URI (vCard 4), `ENCODING=b` (vCard 3); every other `PHOTO` of the card is replaced. (inferred)

## Flaws
- No choice of the square: the middle is cut.
- Animated images keep one frame.

## Open
- PE1 or PE2.
- A crop step.
