---
name: GetIdealPlayerSwitchType
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetIdealPlayerSwitchType

Chooses a player switch type from two positions. Returns 3 up to and including the threshold, and 1 beyond it.

```lua
GetIdealPlayerSwitchType(position: vector3, destination: vector3): uint32
```

## Parameters

- `position` (vector3): World position.
- `destination` (vector3): Target world position.

## Returns

Chooses a player switch type from two positions. Returns 3 up to and including the threshold, and 1 beyond it.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local here = GetEntityCoords(PlayerPedId())
print(GetIdealPlayerSwitchType(here, here + vector3(800.0, 0.0, 0.0)))
```
