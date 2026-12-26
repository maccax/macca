---
name: CreateFootpathTrail
kind: native
category: ENTITY
status: stable
confidence: probable
---

# CreateFootpathTrail

Requests a footpath trail for an entity with the supplied trail settings.

```lua
CreateFootpathTrail(entity: Entity, trailKey: integer, trailOptionA: boolean, trailValueA: number, trailValueB: number, trailOptionB: boolean, trailValueC: number, trailValueD: number, trailValueE: number, trailValueF: number, trailOptionC: boolean, initialize: boolean): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `trailKey` (integer): 32-bit trail definition selector. The identifier scheme is not confirmed yet.
- `trailOptionA` (boolean): Switch passed during trail creation. Its precise effect is not confirmed yet.
- `trailValueA` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailValueB` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailOptionB` (boolean): Switch passed during trail creation. Its precise effect is not confirmed yet.
- `trailValueC` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailValueD` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailValueE` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailValueF` (number): Trail tuning scalar. Units and useful range are not confirmed yet.
- `trailOptionC` (boolean): Switch passed during trail creation. Its precise effect is not confirmed yet.
- `initialize` (boolean): Switch passed during trail creation. Its precise effect is not confirmed yet.

## Returns

True when trail creation reports success.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateFootpathTrail(PlayerPedId(), 0, true, 1.0, 1.0, true, 1.0, 1.0, 1.0, 1.0, true, true))
```
