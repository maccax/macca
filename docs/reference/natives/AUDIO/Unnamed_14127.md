---
name: Unnamed_14127
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_14127

Passes a selector and a managed text payload to a speech request in the 40-slot pool.

```lua
Unnamed_14127(requestIndex: uint32, selector: integer, textObject: managed object): integer
```

## Parameters

- `requestIndex` (uint32): Request slot, 0 through 39 inclusive.
- `selector` (integer): Code selecting an entry, mode or field.
- `textObject` (managed object): Live managed object containing the text payload.

## Returns

integer value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14127` is a placeholder. An idea? Open an issue.
