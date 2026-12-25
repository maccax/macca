---
name: DoesOnTheFlyRenderPresetExist
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# DoesOnTheFlyRenderPresetExist

Checks whether the on-demand rendering preset is registered.

```lua
DoesOnTheFlyRenderPresetExist(presetHash: Hash): boolean
```

## Parameters

- `presetHash` (Hash): On-demand render preset hash.

## Returns

Checks whether the on-demand rendering preset is registered.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- presetHash: on-demand render preset hash
print(DoesOnTheFlyRenderPresetExist(presetHash))
```
