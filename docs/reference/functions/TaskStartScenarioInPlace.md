---
name: TaskStartScenarioInPlace
kind: function
category: TASK
status: stable
confidence: strong
---

# TaskStartScenarioInPlace

Makes a ped do a scenario where they stand.

```lua
TaskStartScenarioInPlace(ped: Ped, name: string, duration?: integer, intro?: boolean): void
```

## Parameters

- `ped` (Ped): The ped.
- `name` (string): A scenario of the game.
- `duration` (integer): Milliseconds; 0: no end.
- `intro` (boolean): true: with its entry animation.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
TaskStartScenarioInPlace(ped, 'my_scenario', 0, true)
```

See also: TaskStartScenarioInPlaceHash, IsPedUsingScenario, ClearPedTasks
