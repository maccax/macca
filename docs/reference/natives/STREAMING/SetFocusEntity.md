---
name: SetFocusEntity
kind: native
category: STREAMING
status: stable
confidence: strong
---

# SetFocusEntity

Moves the streaming focus onto a world entity.

```lua
SetFocusEntity(entity: Entity): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetFocusEntity(PlayerPedId())
```

See also: SetFocusPosAndVel, ClearFocus
