---
name: RequestPedPhoneInteractionFromDescriptor
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPedPhoneInteractionFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
