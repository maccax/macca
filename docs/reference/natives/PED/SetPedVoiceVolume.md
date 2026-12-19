---
name: SetPedVoiceVolume
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedVoiceVolume

Sets the ped's voice volume.

```lua
SetPedVoiceVolume(ped: Ped, volume: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volume` (number): Voice volume level. The unit and maximum remain unconfirmed. Observed values include 10, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedVoiceVolume(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
