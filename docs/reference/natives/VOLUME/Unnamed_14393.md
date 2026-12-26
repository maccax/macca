---
name: Unnamed_14393
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# Unnamed_14393

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a volume update selected by packed flags. The low word and a higher-order flag contribute to the update selector.

```lua
Unnamed_14393(volumeId: integer, flags: int64): void
```

## Parameters

- `volumeId` (integer): Identifier of the target volume.
- `flags` (int64): Packed flags. Bits 11, 12-13 and 27 of the low 32 bits select the update.

## Returns

No return value.

Nobody knows its real name yet: `Unnamed_14393` is a placeholder. An idea? Open an issue.
