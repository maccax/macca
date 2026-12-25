---
name: RequestConditionGroup
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RequestConditionGroup

Requests tracking for a condition group and its members. Processing may be deferred.

```lua
RequestConditionGroup(groupKey: uint32): void
```

## Parameters

- `groupKey` (uint32): Condition group key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: condition group key
RequestConditionGroup(groupKey)
```
