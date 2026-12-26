---
name: SetEntityMaxHealth
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityMaxHealth

Sets the maximum health of a supported entity.

```lua
SetEntityMaxHealth(entity: Entity, maxHealth: integer): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `maxHealth` (integer): Maximum health in hit points. Negative values are ignored.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- a stronger character
local function makeStrong(ped)
    SetEntityMaxHealth(ped, 400)
    SetEntityHealth(ped, 400)
end
```
