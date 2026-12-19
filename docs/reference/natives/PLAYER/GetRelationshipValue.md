---
name: GetRelationshipValue
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetRelationshipValue

Reads the protagonists' relationship score in points. The result is an integer score converted to a number.

```lua
GetRelationshipValue(): number
```

## Returns

Relationship score in points, or 0.0 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRelationshipValue())
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
