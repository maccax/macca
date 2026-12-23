name 'macca-example-exchange'
author 'Macca'
version '1.0.0'
description 'Example: the client and the server talk through network events, started by a command'

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
