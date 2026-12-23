name 'macca-example-queue'
author 'Macca'
version '1.0.0'
description "Exemple : la file d'attente d'un serveur plein, dans l'ordre d'arrivée, avec des priorités et une place gardée après une coupure"

server_scripts {
    'bootstrap/sv_main.lua',
    'locales/*.lua',
    'modules/**/sv_*.lua',
}
