---
name: Unnamed_14821
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14821

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies an indexed component element through its type descriptor to caller-owned storage.

```lua
Unnamed_14821(inputValue: managed value, componentHandle: int64, entryIndex: integer, typeDescriptor: bytes[16], recordOut: output buffer): void
```

## Parameters

- `inputValue` (managed value): Value supplied by the script VM.
- `componentHandle` (int64): Component handle whose generation is validated before use.
- `entryIndex` (integer): Index of the entry within the selected collection. Seen in the game: 0.
- `typeDescriptor` (bytes[16]): Descriptor used to validate the type of the selected component.
- `recordOut` (output buffer): Writable caller-owned record storage.

## Returns

No return value.

## Notes

Experimental client call. The binding supplies reserved slots automatically. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14821` is a placeholder. An idea? Open an issue.
