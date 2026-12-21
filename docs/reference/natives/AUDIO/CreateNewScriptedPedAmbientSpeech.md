---
name: CreateNewScriptedPedAmbientSpeech
kind: native
category: AUDIO
status: stable
confidence: verified
---

# CreateNewScriptedPedAmbientSpeech

Creates a scripted speech request from the same object as PlayPedAmbientSpeechNative.

```lua
CreateNewScriptedPedAmbientSpeech(ped: Ped, speech: address(80)): uint32
```

## Parameters

- `ped` (Ped): The speaking character.
- `speech` (address(80)): The speech object, as bytes (string.pack), its 8-byte header first: +0x08 a context string reference (leave 0 when a code is given), +0x10 the line code (uint32), +0x14 the voice (uint32: 0x257E5BAC and 0x2FE5AF54 for the two main characters), +0x18 the variant (int32, -1 automatic), +0x1C a profile (uint32, 0xA7D938A5), +0x20 a mode (int32, 0), +0x24 4, +0x28 2, +0x2C an optional entity (16 bytes), +0x3C 2, +0x40 2, +0x44 to +0x46 three flags at 1, +0x47 0, +0x48 0, +0x4C an optional code (0).

## Returns

The number of the speech request, to follow.

## Notes

Client only. Seen in game on 18/12/2026: returns a speech number (0 for the first); played by PlaySoundFromScriptedPedAmbientSpeech (12573), the line of a main character heard.

## Example

```lua
local speech = string.pack('<I8I8I4I4i4I4i4I4I4I8I8I4I4BBBBI4I4',
    0, 0, 0x4F245DC9, 0x2FE5AF54, 1, 0xA7D938A5, 0, 4, 2, 0, 0, 2, 2, 1, 1, 1, 0, 0, 0)
local id = CreateNewScriptedPedAmbientSpeech(PlayerPedId(), speech)
-- PlaySoundFromScriptedPedAmbientSpeech (12573, experimental) plays it.
```

See also: PlaySoundFromScriptedPedAmbientSpeech, StopScriptedPedAmbientSpeech, PlayPedAmbientSpeechNative
