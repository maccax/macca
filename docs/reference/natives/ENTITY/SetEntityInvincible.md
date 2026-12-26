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
- `invincible` (boolean): True requests invincibility. False clears the request. Seen in the game: 0, 1.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. Used on a seller. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- a seller nobody can hurt
local function protect(seller)
    SetEntityInvincible(seller, true)
end
```

See also: FreezeEntityPosition, SetEntityCollision, SetEntityLoadCollisionFlag
