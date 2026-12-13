---
name: IsModelInCdimage
kind: function
category: STREAMING
status: stable
confidence: verified
---

# IsModelInCdimage

Checks model availability using the same lookup as IsModelValid.

```lua
IsModelInCdimage(model: Hash): boolean
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

true for a recognized model, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsModelInCdimage("akane"))
```

See also: RequestModel, HasModelLoaded, SetModelAsNoLongerNeeded
