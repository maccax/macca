---
name: ApplyVolumeComponents
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ApplyVolumeComponents

Applies components to a volume. Components of the same type may be replaced. The precise success condition is not confirmed yet.

```lua
ApplyVolumeComponents(volumeId: uint32, componentKey: Hash): boolean
```

## Parameters

- `volumeId` (uint32): Existing volume ID.
- `componentKey` (Hash): Key of the component definition to apply.

## Returns

Boolean result of the operation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(ApplyVolumeComponents(zone, componentKey))
```
