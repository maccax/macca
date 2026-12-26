---
name: RemoveNamedPtfxAsset
kind: native
category: STREAMING
status: stable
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

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Another resource that asked for it keeps it. Macca releases what you got from it when your resource stops.

## Example

```lua
-- the game can forget these effects
RemoveNamedPtfxAsset('scr_generic')
```

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded
