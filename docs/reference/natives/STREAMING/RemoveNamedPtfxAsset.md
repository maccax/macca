---
name: RemoveNamedPtfxAsset
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# RemoveNamedPtfxAsset

Releases a named particle effect asset requested by the script.

```lua
RemoveNamedPtfxAsset(assetHash: Hash): void
```

## Parameters

- `assetHash` (Hash): Name key of a particle effect asset.

## Returns

No direct return value.

## Notes

Client only.

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded
