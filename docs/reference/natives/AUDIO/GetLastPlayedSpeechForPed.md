---
name: GetLastPlayedSpeechForPed
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetLastPlayedSpeechForPed

Returns a numeric key derived from the ped's last speech, or zero when there is no usable speech component.

```lua
GetLastPlayedSpeechForPed(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.

## Returns

Numeric key of the last speech or zero if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLastPlayedSpeechForPed(PlayerPedId()))
```
