---
name: AttachVolumeToEntity
kind: native
category: PED
status: stable
confidence: verified
---

# AttachVolumeToEntity

Attaches a volume to an entity using a translation and rotation.

```lua
AttachVolumeToEntity(volumeId: integer, entity: Entity, offset: vector3, rotation: vector3, rotationOrder: integer = 2, attachOption: boolean = true): void
```

## Parameters

- `volumeId` (integer): Handle of an existing spatial volume.
- `entity` (Entity): World entity used as the target or attachment reference.
- `offset` (vector3): Translation in the local frame, in world distance units.
- `rotation` (vector3): Three rotation components. Their unit and rotation order remain unconfirmed.
- `rotationOrder` (integer): Selector used when composing the three rotations. The mapping to axis orders remains unconfirmed. Observed values include 2.
- `attachOption` (boolean): Additional attach switch. The effect of each state is unresolved. Observed values include true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a round zone that moves with the car you are in
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then
    local zone = CreateVolumeByHash('volSphere', GetEntityCoords(car), vector3(0.0, 0.0, 0.0), vector3(4.0, 4.0, 4.0))
    AttachVolumeToEntity(zone, car, vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0))
end
```
