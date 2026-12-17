---
name: SetModularHudPositionCurrent
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPositionCurrent

Sets the player's race position (the 2 of "2 / 6").

```lua
SetModularHudPositionCurrent(position: integer): void
```

## Parameters

- `position` (integer): The player's rank, from 1.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPositionCurrent(2)
```

See also: SetModularHudPositionTotal, SetModularHudPositionVisible
