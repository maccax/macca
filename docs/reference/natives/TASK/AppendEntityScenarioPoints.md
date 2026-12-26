---
name: AppendEntityScenarioPoints
kind: native
category: TASK
status: stable
confidence: strong
---

# AppendEntityScenarioPoints

Lists the scenario points of an entity, and tells how many there are.

```lua
AppendEntityScenarioPoints(entity: Entity): (integer, table)
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

- `count` (integer): How many points there are.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local count, points = AppendEntityScenarioPoints(PlayerPedId())
print(count, #points)
```
