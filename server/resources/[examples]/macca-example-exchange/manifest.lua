name 'macca-example-exchange'
author 'Macca'
version '1.0.0'
description 'Exemple : un échange entre le client et le serveur par événements réseau, lancé par une commande'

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
