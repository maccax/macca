---
name: DoesFlockEntryExist
kind: native
category: FLOCK
status: stable
confidence: strong
---

# DoesFlockEntryExist

Checks whether an entry still belongs to the flock.

```lua
DoesFlockEntryExist(flockId: integer, entryId: integer): boolean
```

## Parameters

- `flockId` (integer): Existing flock ID.
- `entryId` (integer): ID returned when the entry was added.

## Returns

True if the entry still belongs to the flock.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesFlockEntryExist(0, 0))
```
