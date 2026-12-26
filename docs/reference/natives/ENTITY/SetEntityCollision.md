---
name: SetEntityCollision
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCollision

Changes collision handling for the entity.

```lua
SetEntityCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean, completeDisable: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Seen in the game: 0, 1.
- `keepPhysics` (boolean): When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Seen in the game: 0.
- `completeDisable` (boolean): Chooses the stronger disabling path when collisionEnabled is false. The effect depends on entity class. Seen in the game: 0.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The admin menu removes the collision of the original character it keeps aside. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- a statue that people walk through, then a solid one again
local function ghost(ped)
    FreezeEntityPosition(ped, true) -- without collision, it would fall through the ground
    SetEntityCollision(ped, false, false, false)
end
local function solid(ped)
    SetEntityCollision(ped, true, true, false)
    FreezeEntityPosition(ped, false)
end
```

See also: SetEntityCompletelyDisableCollision, GetEntityCollisionDisabled, FreezeEntityPosition
