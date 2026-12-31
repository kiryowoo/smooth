# A small search box, called with Alt+Space or Win+Space

**Why.** Searching is part of Start, so it always brings the whole panel along. A box that opens anywhere, takes a few letters and is gone
again is what people know from Spotlight. Start and its search stay as they are, so there are two ways to search.

**What one sees.** A field alone, in the upper part of the screen the pointer is on. With the first letter the results open below it, and the
field stays where it is. The best one comes first, the others below headings: apps, open windows, files, settings, commands, web.

**Keys.** Alt+Space and Win+Space, each with its own switch under *Shortcuts*. The same keys close it. ↑ ↓ choose, Enter opens, Ctrl+Enter opens as
administrator, → goes to what else can be done with the result, Esc empties the field and then closes. Not in games. Win and Win+S still open Start.

**Not part of it.** Words inside of files, currencies and units, a new index.

## Approaches

1. *Open Start in the middle of the screen* (`search.start_at`). There already, but it is the large panel with pins and all apps.
2. *A form of Start without the rest.* Start would need to know how it was opened everywhere, and both could not look different.
3. **A panel of its own on the search that is there** (chosen, `What::Lookup`). The same results, habits and files; only the view and the keys are new.

## Parts

- `platform/keys.rs`: `Key::Lookup`, decided in `Machine`, tested key by key. Alt and Win get the meaningless key, so neither menu nor Start opens.
- `shell/search.rs`: `Group` and `grouped`, which put results below headings without changing their order in the state. Tested.
- `shell/views/lookup.rs`: size, place, picture. The height is limited by what is below the field, so the field never moves. Tested.
- `shell/{app,input,overlay}.rs`: what goes for the search in Start goes for the box.
- `core/config.rs`: `general.alt_space`, `general.win_space`, both on.
- With `--try` no keys are taken. `SMOOTH_LOOKUP=1` takes only these two, to try the box beside a running copy.

## Steps

1. Keys with tests. 2. Groups with tests. 3. View with tests, wiring, `--render lookup…`. 4. Settings and texts in all languages.
5. fmt, clippy, all tests, pictures in dark, light, German and Arabic. 6. DESIGN, README, CHANGELOG.
