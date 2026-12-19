---
name: SetRelationshipLowerBound
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetRelationshipLowerBound

Sets the floor used by subsequent relationship-score changes.

```lua
SetRelationshipLowerBound(minimumPoints: integer): void
```

## Parameters

- `minimumPoints` (integer): Relationship-score threshold in points, normally 0-100. Keep the floor at or below the ceiling.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetRelationshipLowerBound(0)
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipUpperBound
