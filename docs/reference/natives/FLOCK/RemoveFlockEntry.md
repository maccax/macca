---
name: RemoveFlockEntry
kind: native
category: FLOCK
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveFlockEntry(0, 0)
```
