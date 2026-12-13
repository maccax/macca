---
name: GetRelationshipValue
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
