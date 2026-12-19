---
name: SetEntityOnlyDamagedByPlayer
kind: native
category: ENTITY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityOnlyDamagedByPlayer(PlayerPedId(), true)
```

See also: SetEntityInvincible
