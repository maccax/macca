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

The entity's opacity value.

## Notes

Client only. The exact scale and bounds of this reading are unconfirmed.

## Example

```lua
print(GetEntityAlpha(PlayerPedId()))
```

See also: IsEntityOccluded, SetEntityVisible
