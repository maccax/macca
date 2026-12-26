---
name: IsPedRunningTaskItemInteraction
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedRunningTaskItemInteraction

Checks whether the ped is performing an item interaction.

```lua
IsPedRunningTaskItemInteraction(ped: Ped, taskOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

true if the ped is performing an item interaction, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedRunningTaskItemInteraction(PlayerPedId(), true))
```

See also: GetScriptTaskStatus
