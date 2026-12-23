---
name: RequestAdditionalCollisionAtCoord
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestAdditionalCollisionAtCoord

The same request as RequestCollisionAtCoord, under another name.

```lua
RequestAdditionalCollisionAtCoord(position: vector3): void
```

## Parameters

- `position` (vector3): The place in the world.

## Returns

No return value.

## Notes

Client only. Both write in the same place: a call to one erases the call to the other in the same frame. Read in the code of the game on 23/12/2026.

## Example

```lua
RequestAdditionalCollisionAtCoord(GetEntityCoords(PlayerPedId()))
```

See also: RequestCollisionAtCoord, HasCollisionLoadedAroundPosition
