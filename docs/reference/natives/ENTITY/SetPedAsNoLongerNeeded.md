---
name: SetPedAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# SetPedAsNoLongerNeeded

Releases the script’s claim on the ped and can clear the supplied reference.

```lua
SetPedAsNoLongerNeeded(pedRef: inout<Ped>): void
```

## Parameters

- `pedRef` (inout<Ped>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- SetPedAsNoLongerNeeded requires writable native storage.
```

See also: SetVehicleAsNoLongerNeeded, DoesThreadOwnThisEntity, SetEntityAsMissionEntity
