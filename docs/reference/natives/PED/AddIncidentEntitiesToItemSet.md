---
name: AddIncidentEntitiesToItemSet
kind: native
category: PED
status: experimental
confidence: strong
---

# AddIncidentEntitiesToItemSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds incident entities to an item set, up to 110 per call and 256 in total.

```lua
AddIncidentEntitiesToItemSet(incidentId: integer, itemSet: integer): void
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `itemSet` (integer): Existing item set with room for entities.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddIncidentEntitiesToItemSet(incidentId, itemSet)
```
