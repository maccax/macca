---
name: ReleaseCondition
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseCondition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
