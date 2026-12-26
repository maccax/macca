---
name: AppendEntityScenarioPoints
kind: native
category: TASK
status: experimental
confidence: strong
---

# AppendEntityScenarioPoints

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends scenario points associated with the entity and returns the number actually added.

```lua
AppendEntityScenarioPoints(entity: Entity, pointList: int64): (integer, int64)
```

## Parameters

- `entity` (Entity): Live entity handle.
- `pointList` (int64): Managed scenario point list reference. New entries are appended.

## Returns

- `result` (integer): Appends scenario points associated with the entity and returns the number actually added.
- `pointList` (int64): Managed scenario point list reference. New entries are appended.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendEntityScenarioPoints(entity, pointList)
```
