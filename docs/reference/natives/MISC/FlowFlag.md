---
name: FlowFlag
kind: native
category: MISC
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FlowFlag(flagHash))
```

See also: GetRelationshipStatInt, SetRelationshipLevel, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
