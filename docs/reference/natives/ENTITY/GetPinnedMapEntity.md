---
name: GetPinnedMapEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetPinnedMapEntity

Returns the entity associated with a ready map pin, or 0 if unavailable.

```lua
GetPinnedMapEntity(pin: integer): Entity
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

The entity associated with a ready map pin, or 0 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPinnedMapEntity(0))
```

See also: UnpinMapEntity, IsMapEntityPinned, PinClosestMapEntity
