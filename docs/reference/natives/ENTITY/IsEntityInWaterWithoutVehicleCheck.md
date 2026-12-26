---
name: IsEntityInWaterWithoutVehicleCheck
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityInWaterWithoutVehicleCheck

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks water contact with a transport related option disabled.

```lua
IsEntityInWaterWithoutVehicleCheck(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

Checks water contact with a transport related option disabled.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsEntityInWaterWithoutVehicleCheck(PlayerPedId()))
```
