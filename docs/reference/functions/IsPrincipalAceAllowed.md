---
name: IsPrincipalAceAllowed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# IsPrincipalAceAllowed

Tells whether a group has a right, without any player.

```lua
IsPrincipalAceAllowed(principal: string, object: string): boolean
```

## Parameters

- `principal` (string): A group or an identity, as in add_ace: group.admin, identifier.macca:...
- `object` (string): The right to check.

## Returns

true when it is allowed to this principal or to one of its parents.

## Notes

Server only.

## Example

```lua
print(IsPrincipalAceAllowed('group.admin', 'command.restart'))
```

See also: IsPlayerAceAllowed
