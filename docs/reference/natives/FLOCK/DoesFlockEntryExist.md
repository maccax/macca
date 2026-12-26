---
name: DoesFlockEntryExist
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# DoesFlockEntryExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an entry still belongs to the flock.

```lua
DoesFlockEntryExist(flockId: integer, entryId: integer): boolean
```

## Parameters

- `flockId` (integer): Existing flock ID.
- `entryId` (integer): ID returned when the entry was added.

## Returns

Checks whether an entry still belongs to the flock.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- flockId: existing flock ID
-- entryId: iD returned when the entry was added
print(DoesFlockEntryExist(flockId, entryId))
```
