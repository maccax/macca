---
name: SetEntityCanBeDamaged
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCanBeDamaged

Enables or disables damage to the entity.

```lua
SetEntityCanBeDamaged(entity: Entity, canBeDamaged: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `canBeDamaged` (boolean): true permits damage, false suppresses it.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetEntityCanBeDamaged(PlayerPedId(), true)
```

See also: GetEntityCanBeDamaged
