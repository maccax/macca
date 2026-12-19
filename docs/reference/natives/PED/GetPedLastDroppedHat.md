---
name: GetPedLastDroppedHat
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedLastDroppedHat

Returns the last hat object dropped by the ped.

```lua
GetPedLastDroppedHat(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the dropped hat object, or 0 when none resolves.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedLastDroppedHat(PlayerPedId()))
```

See also: GetPedRegisterProp
