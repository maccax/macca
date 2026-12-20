---
name: IsPedUsingScenario
kind: function
category: TASK
status: stable
confidence: strong
---

# IsPedUsingScenario

Tells whether a ped is doing this scenario.

```lua
IsPedUsingScenario(ped: Ped, name: string): boolean
```

## Parameters

- `ped` (Ped): The ped.
- `name` (string): A scenario of the game.

## Returns

true when they are doing it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
if IsPedUsingScenario(ped, 'my_scenario') then ClearPedTasks(ped, false) end
```

See also: IsPedUsingScenarioHash
