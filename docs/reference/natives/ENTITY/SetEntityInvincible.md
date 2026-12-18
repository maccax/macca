---
name: SetEntityInvincible
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityInvincible

Enables or clears invincibility for the entity.

```lua
SetEntityInvincible(entity: Entity, invincible: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `invincible` (boolean): True requests invincibility. False clears the request. Observed values (0, 1).

## Returns

No return value.

## Notes

Client only. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. Used on a seller.

## Example

```lua
SetEntityInvincible(ped, true)
```

See also: FreezeEntityPosition, SetEntityCollision, SetEntityLoadCollisionFlag
