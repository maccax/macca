---
name: AttachEntityToVehicleMount
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# AttachEntityToVehicleMount

Requests an entity attachment to a compatible vehicle mount.

```lua
AttachEntityToVehicleMount(carrier: Entity, otherEntity: Entity, mode: boolean, pointKey: integer, mountKey: integer): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.
- `otherEntity` (Entity): Other entity in the link.
- `mode` (boolean): Link mode to confirm.
- `pointKey` (integer): Attachment point selector. Values not confirmed yet.
- `mountKey` (integer): Mount key. Zero lets the engine choose.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function mountOn(carrier, object)
    AttachEntityToVehicleMount(carrier, object, true, 0, 0)
end
```
