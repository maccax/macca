---
name: TaskAnimalUnalerted
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskAnimalUnalerted

Assigns an unalerted behaviour to an animal ped.

```lua
TaskAnimalUnalerted(ped: Ped, durationMs: integer, behaviourId: integer, optionA: boolean, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.
- `behaviourId` (integer): Code selecting an animal behaviour.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
