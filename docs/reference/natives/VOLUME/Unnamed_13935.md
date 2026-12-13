---
name: Unnamed_13935
kind: native
category: VOLUME
status: experimental
confidence: guess
---

# Unnamed_13935

Adds or updates a volume extension from the supplied descriptor. The companion removal operation addresses the same extension type.

```lua
Unnamed_13935(volumeId: integer, descriptor: input buffer): boolean
```

## Parameters

- `volumeId` (integer): Volume to receive the extension.
- `descriptor` (input buffer): Readable extension descriptor covering at least 64 bytes. Only selected fields are copied.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

See also: Unnamed_15053

Nobody knows its real name yet: `Unnamed_13935` is a placeholder. An idea? Open an issue.
