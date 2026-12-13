---
name: SetRelationshipLowerBound
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetRelationshipLowerBound

Sets the floor used by subsequent relationship-score changes.

```lua
SetRelationshipLowerBound(minimumPoints: integer): void
```

## Parameters

- `minimumPoints` (integer): Relationship-score threshold in points, normally 0 to 100. Keep the floor at or below the ceiling.

## Returns

No return value.

## Notes

Client only.

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipUpperBound
