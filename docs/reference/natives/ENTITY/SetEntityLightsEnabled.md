---
name: SetEntityLightsEnabled
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityLightsEnabled

Turns the entity’s lights on or off.

```lua
SetEntityLightsEnabled(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Observed values (1, 0).

## Returns

No return value.

## Notes

Client only.
