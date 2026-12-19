---
name: SetRelationshipState
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetRelationshipState(0)
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
