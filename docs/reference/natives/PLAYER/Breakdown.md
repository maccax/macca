---
name: Breakdown
kind: native
category: PLAYER
status: stable
confidence: strong
---

# Breakdown

Checks whether the protagonists' relationship is in breakdown. Returns false when relationship data is unavailable.

```lua
Breakdown(): boolean
```

## Returns

True during relationship breakdown.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(Breakdown())
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
