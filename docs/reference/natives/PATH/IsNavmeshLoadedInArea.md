---
name: IsNavmeshLoadedInArea
kind: native
category: PATH
status: stable
confidence: strong
---

# IsNavmeshLoadedInArea

Checks navigation mesh coverage between two world-space bounds.

```lua
IsNavmeshLoadedInArea(lowerCorner: vector3, upperCorner: vector3): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.

## Returns

Checks navigation mesh coverage between two world-space bounds.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsNavmeshLoadedInArea(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId())))
```
