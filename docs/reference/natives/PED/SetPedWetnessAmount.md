---
name: SetPedWetnessAmount
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedWetnessAmount

Sets the amount of visible wetness on the ped.

```lua
SetPedWetnessAmount(ped: Ped, wetness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `wetness` (number): Strength of the wetness effect. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: at 1.0 the hair turns dark and slicked and the skin shines with drops; at 0.5, darker hair and a light shine. It dries by itself (0.85 after 2 s, 0.65 after 10 s on a player standing). Since Macca 0.4.6 the others see it on a player (sync_moisture).

## Example

```lua
SetPedWetnessAmount(PlayerPedId(), 1.0)
```

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessHeight
