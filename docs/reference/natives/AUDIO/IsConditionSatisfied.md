---
name: IsConditionSatisfied
kind: native
category: AUDIO
status: stable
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

True if the condition is registered and satisfied.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsConditionSatisfied(0))
```
