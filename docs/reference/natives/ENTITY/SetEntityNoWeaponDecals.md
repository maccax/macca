---
name: SetEntityNoWeaponDecals
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityNoWeaponDecals

Changes whether weapon impact decals are suppressed on the entity.

```lua
SetEntityNoWeaponDecals(entity: Entity, disabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityNoWeaponDecals(PlayerPedId(), true)
```
