---
name: DoesOnTheFlyRenderPresetExist
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# DoesOnTheFlyRenderPresetExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
