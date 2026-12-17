---
name: SetModularHudPositionTotal
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPositionTotal

Sets the total of the race position (the 6 of "2 / 6").

```lua
SetModularHudPositionTotal(total: integer): void
```

## Parameters

- `total` (integer): The number of racers.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPositionTotal(6)
SetModularHudPositionCurrent(2)
SetModularHudPositionVisible(true)
```

See also: SetModularHudPositionCurrent, SetModularHudPositionVisible
