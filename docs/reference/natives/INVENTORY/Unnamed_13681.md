---
name: Unnamed_13681
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# Unnamed_13681

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests an outfit reference in the inventory registry. A reference with a zero first word yields false. The exact additional state tested for a live outfit is not known yet.

```lua
Unnamed_13681(outfitRef: bytes[16]): boolean
```

## Parameters

- `outfitRef` (bytes[16]): Packed outfit reference with the eight-byte value and following four-byte field used by outfit release.

## Returns

Boolean result of the test.

See also: ReleaseOutfit

Nobody knows its real name yet: `Unnamed_13681` is a placeholder. An idea? Open an issue.
