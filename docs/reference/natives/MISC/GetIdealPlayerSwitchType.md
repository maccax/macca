---
name: GetIdealPlayerSwitchType
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetIdealPlayerSwitchType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Chooses a type of change of character from two positions. Returns 3 up to and including the threshold, and 1 beyond it.

```lua
GetIdealPlayerSwitchType(position: vector3, destination: vector3): uint32
```

## Parameters

- `position` (vector3): World position.
- `destination` (vector3): Target world position.

## Returns

3 up to and including the threshold, and 1 beyond it.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local here = GetEntityCoords(PlayerPedId())
print(GetIdealPlayerSwitchType(here, here + vector3(800.0, 0.0, 0.0)))
```
