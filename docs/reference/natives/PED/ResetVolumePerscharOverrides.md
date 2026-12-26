---
name: ResetVolumePerscharOverrides
kind: native
category: PED
status: stable
confidence: strong
---

# ResetVolumePerscharOverrides

Resets overrides for persistent characters associated with the volume.

```lua
ResetVolumePerscharOverrides(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetVolumePerscharOverrides(0)
```
