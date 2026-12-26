---
name: PinClosestMapEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# PinClosestMapEntity

Returns a pin for the nearest matching map entity, or 0 if unavailable.

```lua
PinClosestMapEntity(modelId: Model, position: vector3, pinFlags: integer): integer
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `position` (vector3): Search center in world coordinates. The spatial role of this block is inferred.
- `pinFlags` (integer): Search flags for the nearest matching map instance. Individual bits are not confirmed yet. Seen in the game: 11, 13, 15, 5, 9.

## Returns

A pin for the nearest matching map entity, or 0 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PinClosestMapEntity('akane', GetEntityCoords(PlayerPedId()), 0))
```

See also: UnpinMapEntity, IsMapEntityPinned, GetPinnedMapEntity
