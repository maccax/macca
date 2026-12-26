---
name: IsConditionGroupSatisfied
kind: native
category: AUDIO
status: stable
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

True if the group's combined condition holds, false if the group is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsConditionGroupSatisfied(0))
```
