---
name: GetPhotoModeLightPrimaryWeight
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightPrimaryWeight

Returns the primary weight of the selected photo mode light.

```lua
GetPhotoModeLightPrimaryWeight(lightIndex: uint32): number
```

## Parameters

- `lightIndex` (uint32): Valid index of an existing photo mode light, no visible bounds check.

## Returns

Single-precision number. Reads a floating-point property from an indexed array.

## Notes

Experimental client call.

See also: GetPartnerCharacterHash, ByType
