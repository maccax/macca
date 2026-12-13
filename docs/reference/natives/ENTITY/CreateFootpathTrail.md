---
name: CreateFootpathTrail
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# CreateFootpathTrail

Requests a footpath trail for an entity with the supplied trail settings.

```lua
CreateFootpathTrail(entity: Entity, trailKey: integer, trailOptionA: boolean, trailValueA: number, trailValueB: number, trailOptionB: boolean, trailValueC: number, trailValueD: number, trailValueE: number, trailValueF: number, trailOptionC: boolean, initialize: boolean): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `trailKey` (integer): 32-bit trail definition selector. The identifier scheme is unconfirmed.
- `trailOptionA` (boolean): Switch passed during trail creation. Its precise effect is unconfirmed.
- `trailValueA` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailValueB` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailOptionB` (boolean): Switch passed during trail creation. Its precise effect is unconfirmed.
- `trailValueC` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailValueD` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailValueE` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailValueF` (number): Trail tuning scalar. Units and useful range remain unconfirmed.
- `trailOptionC` (boolean): Switch passed during trail creation. Its precise effect is unconfirmed.
- `initialize` (boolean): Switch passed during trail creation. Its precise effect is unconfirmed.

## Returns

True when trail creation reports success.

## Notes

Experimental client call.
