---
name: SetEntityEntriesEnabledByTypeAndKey
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityEntriesEnabledByTypeAndKey

Applies a switch to matching entity entries, filtered by type and an optional key.

```lua
SetEntityEntriesEnabledByTypeAndKey(entity: Entity, typeCode: integer, enabled: boolean, filterKey: uint32): void
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `typeCode` (integer): Identifies the requested record type. Signed 32-bit input. Its valid application range is unresolved.
- `enabled` (boolean): Switch passed to the operation.
- `filterKey` (uint32): Key that filters the selected records. Unsigned integer input. Its valid application range is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityEntriesEnabledByTypeAndKey(PlayerPedId(), 0, true, 0)
```
