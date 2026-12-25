---
name: RequestModel
kind: function
category: STREAMING
status: stable
confidence: verified
---

# RequestModel

Asks the game to load a model and keeps it loaded for your resource. Loading continues on subsequent frames.

```lua
RequestModel(model: Hash): void
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

No return value.

## Notes

Client only. Give it back with SetModelAsNoLongerNeeded once your entity exists; stopping the resource gives everything back. CreateVehicle and CreatePed do not need it: they load the model themselves.

## Example

```lua
RequestModel("akane")
while not HasModelLoaded("akane") do Wait(0) end
-- create what needs it here, then give it back: until then it stays in the memory of the player
SetModelAsNoLongerNeeded("akane")
```

See also: HasModelLoaded, SetModelAsNoLongerNeeded, IsModelValid
