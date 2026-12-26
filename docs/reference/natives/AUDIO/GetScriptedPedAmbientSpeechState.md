---
name: GetScriptedPedAmbientSpeechState
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetScriptedPedAmbientSpeechState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the state of an ambient speech request. An unknown key returns zero.

```lua
GetScriptedPedAmbientSpeechState(speechId: uint32): integer
```

## Parameters

- `speechId` (uint32): Request returned by CreateNewScriptedPedAmbientSpeech.

## Returns

Reads the state of an ambient speech request. An unknown key returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- speechId: request returned by CreateNewScriptedPedAmbientSpeech
print(GetScriptedPedAmbientSpeechState(speechId))
```
