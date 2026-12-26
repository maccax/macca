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
- `x` (number): X world coordinate in metres. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate in metres.
- `z` (number): Z world coordinate in metres.
- `heading` (number): Heading in degrees. One full turn is 360. Default is 0.
- `isNetwork` (boolean): On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only. In a server script, it changes nothing: every player sees it.
- `missionEntity` (boolean): No effect.
- `preparation` (Hash): Optional: a preparation of the game (its name or hash, for example cypher_gellhornracers_filler_preset), the vehicle as the game prepares it. Load the model first.

## Returns

Vehicle handle, or 0 on failure.

## Notes

Client and server. On the client: call from a yieldable thread; the mission flag has no effect; the preparation gives the paint, the signs, the parts, the load, the plate and the dirt of its vehicle, nearly always the same ones (seen in game on 24 and 26/12/2026, without isNetwork); an unknown name creates nothing and returns 0. With isNetwork, the player who creates it simulates it, the others see a copy that follows it, and the nearest player takes over when they leave or walk away (NetworkHasControlOfEntity). Its place, its movement, its look, its doors and its damage travel. A player has at most 50 at a time (sync_maxScriptEntities). A server can refuse it (entityCreating, sv_entityLockdown): the function then returns 0 and the console says why. It leaves with the resource that created it. On the server: returns at once. The vehicle belongs to no one, players see it when they come near, and whoever drives it simulates it. It stays when players leave, until DeleteEntity or until the resource that created it stops. Give a height close to the ground: it drops onto its wheels. The preparation is only for the client.

## Example

```lua
-- client.lua
CreateThread(function()
    local p = GetEntityCoords(PlayerPedId())
    local vehicle = CreateVehicle("akane", p.x + 6, p.y, p.z, 90.0)
    if vehicle ~= 0 then print(GetEntityCoords(vehicle)) end
end)

-- server.lua: a car that waits for its driver
local car = CreateVehicle("akane", vector3(-2031.6, -5686.0, 3.0), 90.0)
Entity(car).state.owner = "police"
```

See also: CreateVehicleServerSetter, DeleteEntity, GetModelCatalog, IsModelAVehicle, CreateVehicle (native), NetworkHasControlOfEntity
