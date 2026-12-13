---
name: SetRelationshipUpperBound
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetRelationshipUpperBound

Sets the ceiling used by subsequent relationship-score changes.

```lua
SetRelationshipUpperBound(maximumPoints: integer): void
```

## Parameters

- `maximumPoints` (integer): Relationship-score threshold in points, normally 0 to 100. Keep the floor at or below the ceiling.

## Returns

No return value.

## Notes

Client only.

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound
