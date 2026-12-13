---
name: GetEntitySpeed
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntitySpeed

Returns the magnitude of the entity’s velocity in metres per second.

```lua
GetEntitySpeed(entity: Entity): number
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The magnitude of the entity’s velocity in metres per second.

## Notes

Client only.

## Example

```lua
local metresPerSecond = GetEntitySpeed(PlayerPedId())
print(metresPerSecond * 3.6)
```

See also: SetVehicleForwardSpeed, GetEntityVelocity
