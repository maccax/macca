---
name: IsConditionGroupSatisfied
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsConditionGroupSatisfied

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
