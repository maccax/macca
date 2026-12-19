---
name: GetEntityEntriesByTypeAndKey
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityEntriesByTypeAndKey

Builds a result from entries attached to the entity that match a type and optional key. Zero selects the unkeyed path.

```lua
GetEntityEntriesByTypeAndKey(entity: Entity, typeCode: integer, filterKey: uint32): int64
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `typeCode` (integer): Identifies the requested record type. Signed 32-bit input. Its valid application range is unresolved.
- `filterKey` (uint32): Key that filters the selected records. Unsigned integer input. Its valid application range is unresolved.

## Returns

64-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityEntriesByTypeAndKey(PlayerPedId(), 0, 0))
```
