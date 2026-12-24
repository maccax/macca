---
name: SetPedWetnessHeight
kind: native
category: PED
status: stable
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

Client only. Called in game on 22/12/2026: alone, after ClearPedWetness, nothing shows and the amount stays 0. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedWetnessHeight(PlayerPedId(), 1.0)
```

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessAmount
