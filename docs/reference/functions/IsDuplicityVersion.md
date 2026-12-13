---
name: IsDuplicityVersion
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# IsDuplicityVersion

Identifies which side of a shared script is running.

```lua
IsDuplicityVersion(): boolean
```

## Returns

true on the server and false on the client.

## Notes

Client and server.

## Example

```lua
if not IsDuplicityVersion() then print(PlayerId()) end
```

See also: GetCurrentResourceName
