---
name: ConfigurePickupObject
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# ConfigurePickupObject

Applies a pickup descriptor to a compatible existing object.

```lua
ConfigurePickupObject(object: Entity, pickupSettings: bytes[112]): void
```

## Parameters

- `object` (Entity): World object to check.
- `pickupSettings` (bytes[112]): Complete 112-byte descriptor passed by value. Contains pickup options and related references.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ConfigurePickupObject(object, pickupSettings)
```
