---
name: ResetVolumePerscharOverrides
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetVolumePerscharOverrides

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets overrides for persistent characters associated with the volume.

```lua
ResetVolumePerscharOverrides(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetVolumePerscharOverrides(volumeId)
```
