---
name: SetEntityAlpha
kind: native
category: ENTITY
status: stable
confidence: probable
---

# SetEntityAlpha

Sets the entity's opacity.

```lua
SetEntityAlpha(entity: Entity, alpha: integer, alphaOption: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `alpha` (integer): Opacity value. Use 0 for transparent. The full rendering response is unverified. Observed values (0).
- `alphaOption` (boolean): Selects an additional opacity treatment on the drawable. Its visual scope is unconfirmed. Observed values (0).

## Returns

No return value.

## Notes

Client and server. 0 is invisible, 255 fully opaque. The meaning of alphaOption is not known yet: pass false. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetEntityAlpha(PlayerPedId(), 255, false)
```
