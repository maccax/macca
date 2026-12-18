---
name: IsEntityOnScreen
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityOnScreen

Tests whether the entity is reported on screen.

```lua
IsEntityOnScreen(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is reported on screen.

## Notes

Client only. Seen in game on 18/12/2026: a menu waits for the character to be shown.

## Example

```lua
while not IsEntityOnScreen(ped) do Wait(0) end
```

See also: IsEntityOccluded
