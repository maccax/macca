---
name: web_contentMirrors
kind: convar
set_with: set (server only)
default: 
read_by: server
---

# web_contentMirrors

Where players also find your server's files, in the order to try them: a file host in front of your server, or a copy of its data/cache/send/objects folder. Your server then sends almost nothing. The files are encrypted and checked one by one: a host can neither read them nor change them, and players come back to your server for whatever it does not have. Needs web_content 1.

## Values

https addresses separated by spaces, 4 at most

## Example

```cfg
set web_contentMirrors 
```
