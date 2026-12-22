# compat: the layer and `macca-compat.dll`

`macca-compat.dll` gives **converted** scripts a few functions of the previous game that this game does not have at all. It is kept
apart from Macca: you can maintain it, add to it or remove from it without touching the rest. What the two sides exchange is in a
single file that both read: `crates/macca-resources/src/compat.rs`.

## What goes in

1. The game can do it, even in another way: **no**. The script is written the way of the game, or the layer makes its native usable
   (`UiFeedPost...`, `UiPromptSetLiteralText`, `SetBlipName`).
2. Nothing was found in the game, or the function was born with the scripts of the previous one: **yes**, with its page in
   `docs/reference/compat/`.

Today, 45 functions: free text on the screen (`BeginTextCommandDisplayText`..., `SetText...`, `SetDrawOrigin`, the size of a text), a
text typed by the player (`DisplayOnscreenKeyboard`...), lines and surfaces in the world (`DrawLine`, `DrawPoly`, `DrawBox`,
`DrawSphere`), and seven readings that have no open native (`GetLabelText`, `DoesTextLabelExist`, `GetStreetNameFromHashKey`,
`GetNameOfZone`, `GetAnimDuration`, `GetVehicleDirtLevel`, `GetRenderingCam`). The list comes from the DLL itself.

## Loading

- **Optional.** The bridge looks for it next to itself. If it is missing or has another version: one line in the log, and its
  functions do not exist (`nil`). Nothing else changes.
- One export only, `macca_compat() -> *const Compat`: the version, the names, opening and closing a state, and four functions.
- A name used by a script is first a function of the resource, then of the layer, then a native of the game, then an old name, then a
  function of the DLL: the DLL never hides anything.

## During the game

| Function of the DLL | When |
|---|---|
| `call(number, Call)` | a script calls: its arguments, the resource, what the layer lends (`Game`); gives the number of answers, negative for a refusal |
| `tick(Drawn)` | the end of a tick of the client: the texts if they changed, the points of the shapes |
| `stopped(resource, Game)` | a resource stops |
| `typed(number, text, given)` | what the player typed |

- **What the layer lends** (`Game`): the place on the screen of a point of the world, the width of the screen, a text of the game by
  its key, the region of a position, the length of a clip, the dirt of a vehicle, the camera that renders, opening and closing the
  typing box. Never a native of your choice, never an address.
- The state of the DLL belongs to the layer that opened it, one for each script engine. Two calls never run at once, but the thread
  changes: the game does not always run the scripts on the same one. A text you are given lives for the time of the call; the text
  of an answer, until the next call.
- A failure inside the DLL stops at its door: the call is refused, the game goes on.

## Changing it

Adding or removing a function does not change the version: both sides read the list of names. Any other change of `compat.rs` raises
`VERSION`.

Build it with `cargo build --release -p macca-compat`, then put `macca_compat.dll` next to the bridge under the name
`macca-compat.dll`.
