---
name: StartEntityFire
kind: native
category: FIRE
status: stable
confidence: probable
---

# StartEntityFire

Starts a fire attached to a world entity.

```lua
StartEntityFire(entity: Entity, fireScale: number, boneIndex: integer, fireFlags: uint32): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `fireScale` (number): Not a duration: 1.0 and 3.0 give the same fire. Its role is not known.
- `boneIndex` (integer): Likely bone index. Only zero has been observed and the role is not confirmed yet.
- `fireFlags` (uint32): Fire behaviour mask. Zero sets no optional bits. The individual gameplay effects are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Measured in game on 24 and 25/12/2026. A ped on fire dies in less than 0.6 s, whatever its health, even given back ten times a second. To let it burn on its feet: SetEntityProofs(ped, 2, false) in the same frame, right after the call; set before, the fire does not catch. The fire dies by itself after ten seconds, and then kills whatever it still holds, whatever health is left (seen once, with six peds). In three or four seconds, it spreads to an unprotected ped standing against it. Putting a ped out kills it too: see StopEntityFire.

## Example

```lua
-- client: a ped in front of me burns on its feet
CreateThread(function()
    local ped = CreatePed(0, 's_m_x_di_privatesecurity_00', GetEntityCoords(PlayerPedId()) + vector3(0.0, 3.0, 0.0), 180.0, true)
    StartEntityFire(ped, 1.0, 0, 0)
    SetEntityProofs(ped, 2, false)
end)
```

See also: IsEntityOnFire, StopEntityFire, IsEntityBeingDamagedByFire, SetEntityProofs
