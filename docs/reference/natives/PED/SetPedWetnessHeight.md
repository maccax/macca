---
name: SetPedWetnessHeight
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedWetnessHeight

Sets the height reached by wetness on the ped.

```lua
SetPedWetnessHeight(ped: Ped, height: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `height` (number): Height of the wetness boundary. The origin of this measurement is unconfirmed. Observed values include 1.

## Returns

No return value.

## Notes

Client only.

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessAmount
