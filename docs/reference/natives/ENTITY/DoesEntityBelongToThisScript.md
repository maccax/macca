---
name: DoesEntityBelongToThisScript
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesEntityBelongToThisScript

Tests whether the entity belongs to the calling script.

```lua
DoesEntityBelongToThisScript(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity belongs to the calling script.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityBelongToThisScript(PlayerPedId()))
```

See also: IsEntityAMissionEntity
