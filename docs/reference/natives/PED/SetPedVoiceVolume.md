---
name: SetPedVoiceVolume
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedVoiceVolume

Sets the ped’s voice volume.

```lua
SetPedVoiceVolume(ped: Ped, volume: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volume` (number): Voice volume level. The unit and maximum remain unconfirmed. Observed values include 10, 1.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
