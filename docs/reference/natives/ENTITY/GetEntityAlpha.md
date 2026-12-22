---
name: GetEntityAlpha
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityAlpha

Returns the entity's opacity value.

```lua
GetEntityAlpha(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The opacity, from 0 to 255 (opaque).

## Notes

Client only. Checked in game on 22/12/2026: 255 by default, and the number given to SetEntityAlpha.

## Example

```lua
print(GetEntityAlpha(PlayerPedId()))
```

See also: SetEntityAlpha, IsEntityVisible
