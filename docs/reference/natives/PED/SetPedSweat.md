---
name: SetPedSweat
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedSweat

Overrides visible sweat on the ped. A negative value clears the override.

```lua
SetPedSweat(ped: Ped, sweat: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `sweat` (number): Sweat override level. Negative releases the override. The maximum visible level is not confirmed yet. Seen in the game: -1.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: at 100, sweat runs down the chest; the value holds (still 100 after 5 s) and 0 takes it off. Values from 0 to 100. Since Macca 0.4.6 the others see it on a player (sync_moisture).

## Example

```lua
SetPedSweat(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
