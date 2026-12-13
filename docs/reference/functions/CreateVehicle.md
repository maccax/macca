---
name: CreateVehicle
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# CreateVehicle

Creates a catalogue vehicle at world coordinates and waits for its entity handle.

```lua
CreateVehicle(model: Hash, x: number, y: number, z: number, heading: number = 0): Vehicle
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
- `x` (number): X world coordinate in world distance units.
- `y` (number): Y world coordinate in world distance units.
- `z` (number): Z world coordinate in world distance units.
- `heading` (number): Heading in degrees. One full turn is 360. Default is 0.

## Returns

Vehicle handle, or 0 on failure.

## Notes

Client only. Call from a yieldable thread. The model must be a vehicle. Network and mission flags have no effect. Heading is in degrees.

## Example

```lua
CreateThread(function()
    local p = GetEntityCoords(PlayerPedId())
    local vehicle = CreateVehicle("akane", p.x + 6, p.y, p.z, 90.0)
    if vehicle ~= 0 then print(GetEntityCoords(vehicle)) end
end)
```

See also: GetModelCatalog, IsModelAVehicle, CreateVehicle (native)
