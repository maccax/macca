---
name: GetPedResponsibleForDamage
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetPedResponsibleForDamage

Looks up the ped responsible for damage and writes a cause code when available.

```lua
GetPedResponsibleForDamage(entity: Entity): (Entity, Hash)
```

## Parameters

- `entity` (Entity): Entity in the world.

## Returns

- `result` (Entity): Looks up the ped responsible for damage and writes a cause code when available.
- `causeOut` (Hash): Damage cause code when available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedResponsibleForDamage(PlayerPedId()))
```
