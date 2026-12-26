---
name: TaskAnimalUnalerted
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskAnimalUnalerted

Assigns an unalerted behaviour to an animal ped.

```lua
TaskAnimalUnalerted(ped: Ped, durationMs: integer = -1, behaviourId: integer, optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Seen in the game: -1.
- `behaviourId` (integer): Code selecting an animal behaviour.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskAnimalUnalerted(PlayerPedId())
```
