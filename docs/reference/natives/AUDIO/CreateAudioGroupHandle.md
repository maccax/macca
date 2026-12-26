---
name: CreateAudioGroupHandle
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# CreateAudioGroupHandle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
