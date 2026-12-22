---
name: IsEntityVisible
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityVisible

Tests whether the entity is flagged as visible.

```lua
IsEntityVisible(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is flagged as visible.

## Notes

Client only. Checked in game on 22/12/2026, with SetEntityVisible.

## Example

```lua
print(IsEntityVisible(PlayerPedId()))
```

See also: SetEntityVisible
