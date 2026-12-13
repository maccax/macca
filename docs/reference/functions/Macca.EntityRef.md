---
name: Macca.EntityRef
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.EntityRef

Marks a known entity handle as an entity argument for Macca.InvokeNative.

```lua
Macca.EntityRef(entity: Entity): EntityArgument
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

An opaque entity argument marker.

## Notes

Client only.

## Example

```lua
local ped = Macca.EntityRef(PlayerPedId())
print(Macca.InvokeNative("DoesEntityExist", ped, Macca.ResultAsBoolean()))
```

See also: CreateThread
