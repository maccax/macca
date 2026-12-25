---
name: IsConditionSatisfied
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsConditionSatisfied

Reads the result of a registered condition. Returns false if it is missing.

```lua
IsConditionSatisfied(conditionKey: uint32): boolean
```

## Parameters

- `conditionKey` (uint32): Individual condition key.

## Returns

Reads the result of a registered condition. Returns false if it is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- conditionKey: individual condition key
print(IsConditionSatisfied(conditionKey))
```
