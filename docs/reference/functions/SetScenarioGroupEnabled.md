---
name: SetScenarioGroupEnabled
kind: function
category: POPULATION
status: stable
confidence: strong
---

# SetScenarioGroupEnabled

Turns a group of scenarios on or off.

```lua
SetScenarioGroupEnabled(name: string, enabled: boolean): void
```

## Parameters

- `name` (string): A scenario group of the game.
- `enabled` (boolean): true: on.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetScenarioGroupEnabled('my_group', false)
```

See also: SetScenarioGroupEnabledHash
