---
name: GetPedParachuteState
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedParachuteState

Returns the ped's parachute state code.

```lua
GetPedParachuteState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's parachute state code.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
print(GetPedParachuteState(PlayerPedId()))
```

See also: IsPedInParachuteFreeFall, IsPedFalling
