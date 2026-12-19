---
name: GetRelationshipState
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetRelationshipState

Reads the protagonists' relationship state, normally 0-3. Zero is also the fallback when there is no record.

```lua
GetRelationshipState(): integer
```

## Returns

Current relationship stage: 0 running on empty, 1 not so hot, 2 crazy in love, 3 hot together.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRelationshipState())
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
