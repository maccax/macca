---
name: IsScriptedSpeechDisabled
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsScriptedSpeechDisabled

Checks whether scripted speech is disabled for the ped. Also returns true if the ped or its speech data is missing.

```lua
IsScriptedSpeechDisabled(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): A ped in the world.

## Returns

Checks whether scripted speech is disabled for the ped. Also returns true if the ped or its speech data is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptedSpeechDisabled(PlayerPedId()))
```
