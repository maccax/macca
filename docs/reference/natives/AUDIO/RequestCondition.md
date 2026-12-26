---
name: RequestCondition
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RequestCondition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests tracking for a condition and retains a reference if it is already tracked.

```lua
RequestCondition(conditionKey: uint32): void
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
RequestCondition(conditionKey)
```
