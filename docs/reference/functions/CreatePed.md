---
name: CreatePed
kind: function
category: PED
status: stable
confidence: verified
---

# CreatePed

Creates a catalogue character and waits for its entity handle.

```lua
CreatePed(pedType: integer, model: Hash, x: number, y: number, z: number, heading: number = 0, isNetwork: boolean = false, missionEntity: boolean = false): Ped
```

## Parameters

- `pedType` (integer): Compatibility slot. The model determines the character's type. Use 0.
- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
- `x` (number): X world coordinate in metres. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate in metres.
- `z` (number): Z world coordinate in metres.
- `heading` (number): Heading in degrees. One full turn is 360. Default is 0.
- `isNetwork` (boolean): On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only. In a server script, it changes nothing: every player sees it.
- `missionEntity` (boolean): No effect.

## Returns

Ped handle, or 0 on failure.

## Notes

Client and server. On the client: call from a yieldable thread. The model must be a ped. With isNetwork, the player who creates it simulates it, the others see a copy that follows it, and the nearest player takes over when they leave or walk away (NetworkHasControlOfEntity). Its position, gait, clothes, weapon, falls and death travel; the tasks do not. A player has at most 50 at a time (sync_maxScriptEntities). A server can refuse it (entityCreating, sv_entityLockdown): the function then returns 0 and the console says why. It leaves with the resource that created it. Far from the camera, a ped created hidden may stay in the air for a few seconds: seen twice in game on 25/12/2026, 2 metres up for five seconds; with a script camera already facing the place, it touched the ground in less than one. On the server: returns at once, with no player around. The nearest player who sees it simulates it; with nobody near, it keeps its place. It stays when players leave, until DeleteEntity or until the resource that created it stops. Give it orders from the server (TaskGoToCoordAnyMeans, TaskCombatPed: true when a game simulates it), or from the client scripts of the resource, where NetworkHasControlOfEntity is true.

## Example

```lua
CreateThread(function()
    local entry = GetModelCatalog("peds")[1]
    if not entry then return end
    local p = GetEntityCoords(PlayerPedId())
    print(CreatePed(0, entry.hash, p.x + 3, p.y, p.z, 0))
end)
-- server: a guard who walks his round, seen by every player
local guard = CreatePed(0, "s_m_x_di_privatesecurity_00", vector3(-2037.0, -5680.0, 3.0), 180.0)
CreateThread(function()
    while DoesEntityExist(guard) do
        TaskWanderInArea(guard, vector3(-2037.0, -5680.0, 3.0), 15.0, 3.0, 6.0, false) -- false while nobody is near
        Wait(20000)
    end
end)
```

See also: GetModelCatalog, IsModelAPed, ChangePlayerPed, NetworkHasControlOfEntity
