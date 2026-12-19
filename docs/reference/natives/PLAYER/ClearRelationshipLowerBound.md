---
name: ClearRelationshipLowerBound
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearRelationshipLowerBound

Resets the lower relationship-score bound to zero.

```lua
ClearRelationshipLowerBound(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearRelationshipLowerBound()
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
