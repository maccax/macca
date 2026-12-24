---
name: UnpinMapEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# UnpinMapEntity

Releases a map pin obtained by this script.

```lua
UnpinMapEntity(pin: integer): void
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- pin: the number PinMapEntity gave.
UnpinMapEntity(pin)
```

See also: IsMapEntityPinned, GetPinnedMapEntity, PinClosestMapEntity
