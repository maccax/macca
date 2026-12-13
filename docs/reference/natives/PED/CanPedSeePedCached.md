---
name: CanPedSeePedCached
kind: native
category: PED
status: stable
confidence: strong
---

# CanPedSeePedCached

Returns the cached visibility result from the observing ped to the target ped.

```lua
CanPedSeePedCached(ped: Ped, targetPed: Ped): uint32
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `targetPed` (Ped): Ped targeted by the first character.

## Returns

The cached visibility result from the observing ped to the target ped.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
local function query(ped, targetPed)
    return CanPedSeePedCached(ped, targetPed)
end
```

See also: GetIsPedInDisputeWithPed, CanPedHearTargetPed
