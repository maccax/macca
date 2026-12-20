---
name: DisplayHelpTextFromStringLabel
kind: function
category: HUD
status: stable
confidence: strong
---

# DisplayHelpTextFromStringLabel

The old name of EndTextCommandDisplayHelp.

```lua
DisplayHelpTextFromStringLabel(shape: integer, loop: boolean, beep: boolean, duration?: integer): void
```

## Parameters

- `shape` (integer): Read and ignored.
- `loop` (boolean): Read and ignored.
- `beep` (boolean): Read and ignored.
- `duration` (integer): Milliseconds, or -1.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
DisplayHelpTextFromStringLabel(0, false, true, -1)
```

See also: EndTextCommandDisplayHelp
