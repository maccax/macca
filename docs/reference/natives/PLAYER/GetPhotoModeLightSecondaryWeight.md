---
name: GetPhotoModeLightSecondaryWeight
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightSecondaryWeight

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the secondary weight of the selected photo mode light.

```lua
GetPhotoModeLightSecondaryWeight(lightIndex: uint32): number
```

## Parameters

- `lightIndex` (uint32): Valid index of an existing photo mode light, no visible bounds check.

## Returns

Single-precision number. Reads the floating-point value adjacent to the other indexed scalar in the same sequence of records.

## Notes

Experimental client call.

See also: GetPartnerCharacterHash, ByType
