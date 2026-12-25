---
name: ReleaseCondition
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseCondition

Releases one reference to a condition and removes it when the last reference is released.

```lua
ReleaseCondition(conditionKey: uint32): void
```

## Parameters

- `conditionKey` (uint32): Individual condition key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- conditionKey: individual condition key
ReleaseCondition(conditionKey)
```
