---
name: WouldEntityBeOccluded
kind: native
category: ENTITY
status: stable
confidence: strong
---

# WouldEntityBeOccluded

Tests whether a model placed at the given world position would be occluded.

```lua
WouldEntityBeOccluded(modelId: Model, position: vector3): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

True if a model placed at the given world position would be occluded.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WouldEntityBeOccluded('akane', GetEntityCoords(PlayerPedId())))
```

See also: IsTrackedEntityVisible, SetEntityShouldFreezeWaitingOnCollision
