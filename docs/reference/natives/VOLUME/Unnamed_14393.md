---
name: Unnamed_14393
kind: native
category: VOLUME
status: experimental
confidence: guess
---

# Unnamed_14393

Applies a volume update selected by packed flags. The low word and a higher-order flag contribute to the update selector.

```lua
Unnamed_14393(volumeId: integer, flags: int64): void
```

## Parameters

- `volumeId` (integer): Identifies the volume to use. Signed 32-bit input. Its valid application range is unresolved.
- `flags` (int64): Packed flags. Bits 11, 12 to 13 and 27 of the low 32 bits select the update. Observed values (101376).

## Returns

No return value.

Nobody knows its real name yet: `Unnamed_14393` is a placeholder. An idea? Open an issue.
