---
name: RequestCondition
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestCondition

Requests tracking for a condition and retains a reference if it is already tracked.

```lua
RequestCondition(conditionKey: uint32): void
```

## Parameters

- `conditionKey` (uint32): Individual condition key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestCondition(0)
```
