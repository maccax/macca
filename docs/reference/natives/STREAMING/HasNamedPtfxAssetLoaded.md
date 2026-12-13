---
name: HasNamedPtfxAssetLoaded
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# HasNamedPtfxAssetLoaded

Checks whether a named particle effect asset is loaded.

```lua
HasNamedPtfxAssetLoaded(assetHash: Hash): boolean
```

## Parameters

- `assetHash` (Hash): Name key of a particle effect asset.

## Returns

True if a named particle effect asset is loaded, otherwise false.

## Notes

Client only.

See also: RemoveNamedPtfxAsset, RequestNamedPtfxAsset
