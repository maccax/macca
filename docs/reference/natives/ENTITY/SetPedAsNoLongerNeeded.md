---
name: SetPedAsNoLongerNeeded
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetPedAsNoLongerNeeded

Releases the script's claim on the ped and can clear the supplied reference.

```lua
SetPedAsNoLongerNeeded(pedRef: Ped): void
```

## Parameters

- `pedRef` (Ped): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client only. Checked in game on 19/12/2026: the ped is given back to the game, which removed it at once.

## Example

```lua
SetPedAsNoLongerNeeded(PlayerPedId())
```

See also: SetVehicleAsNoLongerNeeded, DoesThreadOwnThisEntity, SetEntityAsMissionEntity
