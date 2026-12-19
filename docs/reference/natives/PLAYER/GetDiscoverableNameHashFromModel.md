---
name: GetDiscoverableNameHashFromModel
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetDiscoverableNameHashFromModel

Returns the name discovery key associated with the model, or zero if lookup fails.

```lua
GetDiscoverableNameHashFromModel(modelId: Model): Hash
```

## Parameters

- `modelId` (Model): Identifier accepted by the model registry.

## Returns

Signed 32-bit integer.

## Notes

Experimental client call.
