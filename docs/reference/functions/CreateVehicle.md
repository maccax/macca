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
CreateVehicle(model: Hash, x: number, y: number, z: number, heading: number = 0, isNetwork: boolean = false, missionEntity: boolean = false, preparation: Hash = nil): Vehicle
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
- `x` (number): X world coordinate in world distance units. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate in world distance units.
- `z` (number): Z world coordinate in world distance units.
- `heading` (number): Heading in degrees. One full turn is 360. Default is 0.
- `isNetwork` (boolean): No effect.
- `missionEntity` (boolean): No effect.
- `preparation` (Hash): Optional: a preparation of the game (its name or hash, for example cypher_gellhornracers_filler_preset), the vehicle as the game prepares it. Load the model first.

## Returns

Vehicle handle, or 0 on failure.

## Notes

Client and server. On the client: call from a yieldable thread; network and mission flags have no effect; the preparation is not yet seen in game. On the server: returns at once. The vehicle belongs to no one, players see it when they come near, and whoever drives it simulates it. It stays when players leave, until DeleteEntity or until the resource that created it stops. Give a height close to the ground: it drops onto its wheels. The preparation is only for the client.

## Example

```lua
CreateThread(function()
    local p = GetEntityCoords(PlayerPedId())
    local vehicle = CreateVehicle("akane", p.x + 6, p.y, p.z, 90.0)
    if vehicle ~= 0 then print(GetEntityCoords(vehicle)) end
end)
-- server: a car that waits for its driver
local car = CreateVehicle("akane", vector3(-2031.6, -5686.0, 3.0), 90.0)
Entity(car).state.owner = "police"
```

See also: CreateVehicleServerSetter, DeleteEntity, GetModelCatalog, IsModelAVehicle, CreateVehicle (native)
