---
name: RequestPedPhoneInteractionFromDescriptor
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPedPhoneInteractionFromDescriptor

Requests a phone interaction for the ped using a descriptor.

```lua
RequestPedPhoneInteractionFromDescriptor(ped: Ped, descriptor: bytes[56]): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `descriptor` (bytes[56]): Initialized phone interaction descriptor.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- descriptor: initialized phone interaction descriptor
RequestPedPhoneInteractionFromDescriptor(PlayerPedId(), descriptor)
```
