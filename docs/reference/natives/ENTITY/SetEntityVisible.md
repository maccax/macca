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

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetEntityVisible(PlayerPedId(), true)
```

See also: GetEntityAlpha, IsEntityOnScreen, IsPedReadyToRender
