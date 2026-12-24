---
name: web_content
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# web_content

Lets players download your server's files before they enter, while their game is closed: the signed list at /content and each file at /content/<first two characters>/<hash>, over TCP on the server's port. Everything there is encrypted: the keys only go to a player you have accepted. Anyone can read the names of your resources and files in the list; 0 closes it, and players then download everything once their game is running, through the game connection.

## Values

0 or 1

## Example

```cfg
set web_content 1
```
