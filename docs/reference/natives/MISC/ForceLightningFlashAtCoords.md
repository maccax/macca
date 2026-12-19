---
name: ForceLightningFlashAtCoords
kind: native
category: MISC
status: stable
confidence: strong
---

# ForceLightningFlashAtCoords

Requests a lightning flash at the specified world location.

```lua
ForceLightningFlashAtCoords(position: vector3): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ForceLightningFlashAtCoords(GetEntityCoords(PlayerPedId()))
```
