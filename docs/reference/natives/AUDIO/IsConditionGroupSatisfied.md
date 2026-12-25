---
name: IsConditionGroupSatisfied
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsConditionGroupSatisfied

Reads the combined result of a condition group. Returns false for a missing group.

```lua
IsConditionGroupSatisfied(groupKey: uint32): boolean
```

## Parameters

- `groupKey` (uint32): Condition group key.

## Returns

Reads the combined result of a condition group. Returns false for a missing group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: condition group key
print(IsConditionGroupSatisfied(groupKey))
```
