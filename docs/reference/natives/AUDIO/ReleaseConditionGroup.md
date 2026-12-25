---
name: ReleaseConditionGroup
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# ReleaseConditionGroup

Releases the requested condition group and removes its result from the registry.

```lua
ReleaseConditionGroup(groupKey: uint32): void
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
ReleaseConditionGroup(groupKey)
```
