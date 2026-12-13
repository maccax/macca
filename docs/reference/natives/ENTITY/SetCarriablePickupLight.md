---
name: SetCarriablePickupLight
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetCarriablePickupLight

Changes the pickup light on a carriable entity.

```lua
SetCarriablePickupLight(carriable: Entity, enabled: boolean): void
```

## Parameters

- `carriable` (Entity): Handle of an entity that supports carrying.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Observed values (0, 1).

## Returns

No return value.

## Notes

Client only.
