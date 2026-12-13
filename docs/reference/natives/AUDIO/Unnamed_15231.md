---
name: Unnamed_15231
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_15231

Updates a speech request from a managed object. Indices 0 to 99 select pool entries and higher indices select a fallback.

```lua
Unnamed_15231(requestIndex: uint32, textObject: managed object): void
```

## Parameters

- `requestIndex` (uint32): Request slot, 0 through 99 inclusive.
- `textObject` (managed object): Live managed object containing the text payload.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15231` is a placeholder. An idea? Open an issue.
