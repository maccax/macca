---
name: FlowFlag
kind: native
category: MISC
status: experimental
confidence: verified
---

# FlowFlag

Tests whether a story progression flag is present. Unknown flags return false.

```lua
FlowFlag(flagHash: Hash): boolean
```

## Parameters

- `flagHash` (Hash): Story flag name or hash. The keys "flowchapter1complete" and "flowchapter2complete" track chapter completion. Zero and unknown keys return false. Examples: 1677193963, 901846654, 1202731612, 0x98175B29.

## Returns

True if the flag is present, otherwise false.

## Notes

Client only.

See also: GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
