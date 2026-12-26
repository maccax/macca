---
name: SetEntityVisible
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityVisible

Shows or hides the entity.

```lua
SetEntityVisible(entity: Entity, visible: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `visible` (boolean): true shows the entity, false hides it.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Seen in game on 22/12/2026: what a hidden ped holds disappears with it. On your own ped, or the vehicle you drive, the other players see it too, within half a second (the server can turn that off: sync_opacity).

## Example

```lua
SetEntityVisible(PlayerPedId(), true)
```

See also: IsEntityVisible, SetEntityAlpha
