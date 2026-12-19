---
name: ApplyVolumeComponents
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ApplyVolumeComponents

Applies components to a volume. Components of the same type may be replaced. The precise success condition is unconfirmed.

```lua
ApplyVolumeComponents(volumeId: uint32, componentKey: Hash): boolean
```

## Parameters

- `volumeId` (uint32): Existing volume ID.
- `componentKey` (Hash): Key of the component definition to apply.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.
