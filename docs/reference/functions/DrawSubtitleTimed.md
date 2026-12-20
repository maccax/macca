---
name: DrawSubtitleTimed
kind: function
category: HUD
status: stable
confidence: strong
---

# DrawSubtitleTimed

The old name of EndTextCommandPrint.

```lua
DrawSubtitleTimed(duration: integer): void
```

## Parameters

- `duration` (integer): Milliseconds.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
DrawSubtitleTimed(5000, true)
```

See also: EndTextCommandPrint
