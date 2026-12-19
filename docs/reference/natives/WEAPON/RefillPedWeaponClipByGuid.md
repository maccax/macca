---
name: RefillPedWeaponClipByGuid
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# RefillPedWeaponClipByGuid

Refills the specified clip up to its capacity and available ammunition. The request is capped at 25,000. Returns false on lookup failure.

```lua
RefillPedWeaponClipByGuid(ped: Ped, weaponGuid: bytes[16]): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `weaponGuid` (bytes[16]): Sixteen-byte identifier of the weapon instance or its clip.

## Returns

Boolean. Returns false if lookup fails.

## Notes

Experimental client call.
