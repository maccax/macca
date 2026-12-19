---
name: RemoveFlockEntry
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# RemoveFlockEntry

Removes or compacts an entry in the record collection tested by the companion lookup.

```lua
RemoveFlockEntry(flockId: integer, entryId: integer): void
```

## Parameters

- `flockId` (integer): Flock whose collection is changed.
- `entryId` (integer): Identifier of the registry entry.

## Returns

No return value.

## Notes

Experimental client call.
