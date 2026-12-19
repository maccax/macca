---
name: IsMapEntityPinned
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsMapEntityPinned

Tests whether the map pin has reached the state in which its entity can be retrieved.

```lua
IsMapEntityPinned(pin: integer): boolean
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

True if the map pin has reached the state in which its entity can be retrieved.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMapEntityPinned(0))
```

See also: UnpinMapEntity, GetPinnedMapEntity, PinClosestMapEntity
