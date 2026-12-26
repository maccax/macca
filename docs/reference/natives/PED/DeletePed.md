---
name: DeletePed
kind: native
category: PED
status: stable
confidence: verified
---

# DeletePed

Removes a ped from the world.

```lua
DeletePed(ped: Ped): void
```

## Parameters

- `ped` (Ped): The ped to remove.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. DeleteEntity does the same for a ped, a vehicle or an object. The number no longer works afterwards.

## Example

```lua
local guard = CreatePed(0, 'ag_beuz_m_00', GetEntityCoords(PlayerPedId()) + vector3(0.0, 2.0, 0.0), 0.0)
Wait(5000)
DeletePed(guard)
```

See also: DeleteEntity, DoesEntityExist
