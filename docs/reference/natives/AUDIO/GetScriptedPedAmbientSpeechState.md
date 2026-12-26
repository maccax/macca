---
name: GetScriptedPedAmbientSpeechState
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetScriptedPedAmbientSpeechState

Reads the state of an ambient speech request. An unknown key returns zero.

```lua
GetScriptedPedAmbientSpeechState(speechId: uint32): integer
```

## Parameters

- `speechId` (uint32): Request returned by CreateNewScriptedPedAmbientSpeech.

## Returns

The ambient speech request state, or 0 for an unknown key.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedPedAmbientSpeechState(0))
```
