---
name: ClearRelationshipUpperBound
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearRelationshipUpperBound

Resets the upper relationship-score bound to 100 points.

```lua
ClearRelationshipUpperBound(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearRelationshipUpperBound()
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, SetRelationshipLowerBound, SetRelationshipUpperBound
