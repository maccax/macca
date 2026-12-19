---
name: GetFilteredCollectables
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetFilteredCollectables

Builds a collection result using two selectors and an optional filter. A zero filter admits all entries.

```lua
GetFilteredCollectables(firstId: integer, secondId: integer, filter: integer): int64
```

## Parameters

- `firstId` (integer): First collection classification key.
- `secondId` (integer): Second collection classification key.
- `filter` (integer): Optional filter, zero allows all entries.

## Returns

64-bit value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetFilteredCollectables(0, 0, 0))
```
