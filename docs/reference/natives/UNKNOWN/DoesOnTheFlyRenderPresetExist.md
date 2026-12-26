---
name: DoesOnTheFlyRenderPresetExist
kind: native
category: UNKNOWN
status: stable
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

True if the requested on-demand rendering preset is registered.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesOnTheFlyRenderPresetExist(presetHash))
```
