---
name: TimeSincePedLastShot
kind: native
category: PED
status: stable
confidence: strong
---

# TimeSincePedLastShot

Returns the elapsed time in seconds since the event associated with the ped's last shot.

```lua
TimeSincePedLastShot(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The elapsed time in seconds since the event associated with the ped's last shot.

## Notes

Client only. The elapsed time is converted to seconds. The association with a shot still needs independent confirmation.

## Example

```lua
print(TimeSincePedLastShot(PlayerPedId()))
```

See also: IsPedReloading, GetPedCurrentHeldWeapon
