---
name: SetEntityOnlyDamagedByPlayer
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityOnlyDamagedByPlayer

Restricts damage to the player as a source when enabled.

```lua
SetEntityOnlyDamagedByPlayer(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Observed values (0).

## Returns

No return value.

## Notes

Client only.

See also: SetEntityInvincible
