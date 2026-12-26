---
name: AddIncidentEntitiesToItemSet
kind: native
category: PED
status: stable
confidence: strong
---

# AddIncidentEntitiesToItemSet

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddIncidentEntitiesToItemSet(0, 0)
```
