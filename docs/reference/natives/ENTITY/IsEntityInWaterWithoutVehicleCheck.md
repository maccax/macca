---
name: IsEntityInWaterWithoutVehicleCheck
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInWaterWithoutVehicleCheck

Checks water contact with a transport related option disabled.

```lua
IsEntityInWaterWithoutVehicleCheck(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

True if the entity touches water with the transport option disabled.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInWaterWithoutVehicleCheck(PlayerPedId()))
```
