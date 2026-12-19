---
name: GetRelationshipStatInt
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetRelationshipStatInt

Looks up an integer relationship setting, including thresholds used to select a relationship state. A missing key yields zero.

```lua
GetRelationshipStatInt(statHash: Hash): integer
```

## Parameters

- `statHash` (Hash): Relationship setting key. Score thresholds use 0x2948DE57 for stage 0, 0x8D39A637 for stage 1, 0x7B63028A for stage 2 and 0xF1ACEF1C for stage 3.

## Returns

Integer setting or threshold in relationship points, or zero for an unknown key.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRelationshipStatInt(statHash))
```

See also: FlowFlag, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
