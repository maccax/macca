---
name: CreatePlayerActionFromDescriptor
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# CreatePlayerActionFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates an action from a descriptor and returns its ID.

```lua
CreatePlayerActionFromDescriptor(descriptor: bytes[32]): uint32
```

## Parameters

- `descriptor` (bytes[32]): Sixteen-byte entity handle, two four-byte codes and a one-byte option.

## Returns

Creates an action from a descriptor and returns its ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreatePlayerActionFromDescriptor(descriptor)
```
