---
name: CancelOnscreenKeyboard
kind: function
category: MISC
status: stable
confidence: verified
---

# CancelOnscreenKeyboard

Closes the text being asked: UpdateOnscreenKeyboard then gives 2.

```lua
CancelOnscreenKeyboard(): void
```

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. It also closes when the resource that asked stops. Seen in game on 20/12/2026.

## Example

```lua
CancelOnscreenKeyboard()
```

See also: DisplayOnscreenKeyboard
