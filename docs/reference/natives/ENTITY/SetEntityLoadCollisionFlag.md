---
name: SetEntityLoadCollisionFlag
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityLoadCollisionFlag

Changes the entity's request for collision data.

```lua
SetEntityLoadCollisionFlag(entity: Entity, loadCollision: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `loadCollision` (boolean): True requests collision loading for this entity, false clears the flag. Seen in the game: 1, 0.

## Returns

No return value.

## Notes

Client only. Asks the game to keep the ground loaded around this entity. It does not bring the ground to a faraway place: measured on 23/12/2026 with a frozen object 430 to 700 metres from the player, HasCollisionLoadedAroundPosition still returned false after 5 seconds. To prepare a place, use RequestCollisionAtCoord; to hold an entity until its ground is there, FreezeEntityPosition.

## Example

```lua
local ped = PlayerPedId()
SetEntityLoadCollisionFlag(ped, true)
```

See also: FreezeEntityPosition, SetEntityInvincible, SetEntityShouldFreezeWaitingOnCollision, RequestCollisionAtCoord
