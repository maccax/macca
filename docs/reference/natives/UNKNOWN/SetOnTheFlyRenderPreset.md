---
name: SetOnTheFlyRenderPreset
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetOnTheFlyRenderPreset

Selects an on-demand rendering preset. A switch can be rejected while renders are queued.

```lua
SetOnTheFlyRenderPreset(presetHash: Hash): boolean
```

## Parameters

- `presetHash` (Hash): On-demand render preset hash.

## Returns

Selects an on-demand rendering preset. A switch can be rejected while renders are queued.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- presetHash: on-demand render preset hash
print(SetOnTheFlyRenderPreset(presetHash))
```
