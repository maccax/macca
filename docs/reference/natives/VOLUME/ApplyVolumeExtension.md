---
name: ApplyVolumeExtension
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# ApplyVolumeExtension

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Installs a volume extension from a descriptor and reports success.

```lua
ApplyVolumeExtension(volumeId: integer, descriptor: bytes[64]): boolean
```

## Parameters

- `volumeId` (integer): Valid volume ID.
- `descriptor` (bytes[64]): 64-byte volume settings block.

## Returns

Installs a volume extension from a descriptor and reports success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: valid volume ID
-- descriptor: 64-byte volume settings block
print(ApplyVolumeExtension(volumeId, descriptor))
```
