---
name: SetPedToRagdollWithRequest
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedToRagdollWithRequest

Makes a ped fall.

```lua
SetPedToRagdollWithRequest(ped: Ped, request: bytes[128]): boolean
```

## Parameters

- `ped` (Ped): The ped.
- `request` (bytes[128]): What to do: the kind of fall (0x1D381118 is the ordinary one) as a uint32, then the shortest and the longest time in milliseconds, as int32; the rest is zero.

## Returns

true when the ped falls.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
SetPedToRagdollWithRequest(PlayerPedId(), string.pack('<I4i4i4', 0x1D381118, 2000, 2000) .. string.rep('\0', 116))
```

See also: SetPedCanRagdoll, IsPedRagdoll
