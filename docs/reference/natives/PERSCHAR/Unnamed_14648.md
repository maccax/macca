---
name: Unnamed_14648
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# Unnamed_14648

Reads the owner context identifier and tag of a persistent character. A missing context yields zero and 255 in the outputs.

```lua
Unnamed_14648(character: Perschar, contextOut: output buffer (4 bytes minimum), tagOut: output buffer (1 bytes minimum)): boolean
```

## Parameters

- `character` (Perschar): Live persistent-character reference.
- `contextOut` (output buffer (4 bytes minimum)): Writable caller-owned context storage.
- `tagOut` (output buffer (1 bytes minimum)): Writable caller-owned tag storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14648` is a placeholder. An idea? Open an issue.
