---
name: SetMinimapFowRevealCoordinate
kind: native
category: MAP
status: stable
confidence: strong
---

# SetMinimapFowRevealCoordinate

Marks a position for reveal in the minimap exploration mask.

```lua
SetMinimapFowRevealCoordinate(position: vector3, layerHash: Hash): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `layerHash` (Hash): Name key selecting a minimap exploration layer.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimapFowRevealCoordinate(GetEntityCoords(PlayerPedId()), layerHash)
```
