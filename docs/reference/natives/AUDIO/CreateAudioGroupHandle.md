---
name: CreateAudioGroupHandle
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# CreateAudioGroupHandle

Creates an audio group handle and stores a copy in the current context. Returns a null handle on failure.

```lua
CreateAudioGroupHandle(): bytes[16]
```

## Returns

Creates an audio group handle and stores a copy in the current context. Returns a null handle on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(CreateAudioGroupHandle())
```
