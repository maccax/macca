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
- `x` (number): X world coordinate in world distance units. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate in world distance units.
- `z` (number): Z world coordinate in world distance units.
- `heading` (number): Heading in degrees. One full turn is 360. Default is 0.
- `isNetwork` (boolean): true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only.
- `missionEntity` (boolean): No effect.

## Returns

Ped handle, or 0 on failure.

## Notes

Client only. Call from a yieldable thread. The model must be a ped. With isNetwork, the player who creates it simulates it, the others see a copy that follows it, and the nearest player takes over when they leave or walk away (NetworkHasControlOfEntity). Its position, gait, clothes, weapon, falls and death travel; the tasks do not. A player has at most 50 at a time (sync_maxScriptEntities). A server can refuse it (entityCreating, sv_entityLockdown): the function then returns 0 and the console says why. It leaves with the resource that created it.

## Example

```lua
CreateThread(function()
    local entry = GetModelCatalog("peds")[1]
    if not entry then return end
    local p = GetEntityCoords(PlayerPedId())
    print(CreatePed(0, entry.hash, p.x + 3, p.y, p.z, 0))
end)
```

See also: GetModelCatalog, IsModelAPed, ChangePlayerPed, NetworkHasControlOfEntity
