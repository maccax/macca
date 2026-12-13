---
name: SetRelationshipState
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetRelationshipState

Selects the protagonists' relationship state and clears pending score changes when the state changes.

```lua
SetRelationshipState(bondState: integer): void
```

## Parameters

- `bondState` (integer): Relationship stage, 0 running on empty, 1 not so hot, 2 crazy in love, 3 hot together. Story progress can change the displayed label. Examples: 0, 1, 3.

## Returns

No return value.

## Notes

Client only.

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
