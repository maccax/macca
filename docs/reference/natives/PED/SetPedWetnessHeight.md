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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedWetnessHeight(PlayerPedId(), 1.0)
```

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessAmount
