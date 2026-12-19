---
name: GetPlayingSpeechForPed
kind: native
category: PED
status: stable
confidence: strong
---

# GetPlayingSpeechForPed

Returns a key associated with the current speech of the ped, or zero if the component is missing.

```lua
GetPlayingSpeechForPed(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.

## Returns

Unsigned 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayingSpeechForPed(PlayerPedId()))
```
