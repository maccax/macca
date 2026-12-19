---
name: SetRelationshipUpperBound
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetRelationshipUpperBound

Sets the ceiling used by subsequent relationship-score changes.

```lua
SetRelationshipUpperBound(maximumPoints: integer): void
```

## Parameters

- `maximumPoints` (integer): Relationship-score threshold in points, normally 0-100. Keep the floor at or below the ceiling.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetRelationshipUpperBound(0)
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound
