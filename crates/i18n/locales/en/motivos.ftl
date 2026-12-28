# Reasons for the errors of the change manager and the router client
# (crates/panel/src/changes/motivo.rs). They are lower-case fragments: they
# follow other text («Invalid request: …») or appear in the History. The
# keys that end up in the History are stored in users' databases: never
# rename or delete them.

## Router client
motivo-router-red = could not connect to the router
motivo-router-credenciales = the router does not accept the username or password
motivo-router-bloqueado = the router has locked sign-in after too many failed attempts; wait until it lifts the lock
motivo-router-otra-sesion = the router already has another administration session open
motivo-router-sesion = the session with the router expires right away
motivo-router-rechaza = the router rejected the request
motivo-router-sin-configurar = the panel does not have the router's address and credentials yet
motivo-router-inesperada = the router gave an answer the panel did not expect
motivo-router-sin-instancia = the router no longer has that item

## Manager errors without a reason of their own
motivo-sin-cambios = there is nothing to change
motivo-en-curso = another change is in progress
motivo-cola-llena = there are already { $max } changes in the queue: wait for them to be applied or remove one
motivo-palabra = the confirmation word does not match
motivo-token = the prepared change has expired or was already used; review it again
motivo-verificacion = the router does not show the change

## Blocks
motivo-bloqueo-ip-lan = changing the router's IP would cut the panel's own connection; do it from the router's web page
motivo-bloqueo-secretos-basica = how the router's basic web page stores keys has not been checked on a real router yet
motivo-deshacer-solo-tapados = only a key the router does not let anyone read changed: there is no previous value to go back to

## Values
motivo-longitud = { $forma ->
    [rango] from { $min } to { $max }
    [minimo] at least { $min }
    [maximo] at most { $max }
    [exactas] { $exactas }
   *[nada] only
} { $ascii ->
    [si] ASCII characters
   *[no] bytes
}{ $hex ->
    [no] {""}
   *[otro] {" "}or { $hex } hexadecimal digits
}
motivo-valor-longitud = { $campo }: must have { motivo-longitud }
motivo-valor-longitud-con-valor = { $campo }: “{ $valor }” is not valid: it must have { motivo-longitud }
motivo-valor-caracteres = { $campo }: contains characters that are not allowed
motivo-valor-no-valido = { $campo }: “{ $valor }” is not a valid value
motivo-condicion-vacia = { $campo }: cannot be turned on with { $valor } empty; no device would match and the router would stop handing out new IPs
motivo-difiere-campo = { $campo }: expected “{ $esperado }” but the router has “{ $leido }”

## Planificación y comprobación (changes/router.rs)
motivo-funcion-desconocida = the panel does not know that function
motivo-parametro-desconocido = the request has a field that function does not have
motivo-no-se-borra = that function's items cannot be deleted this way
motivo-vacio-no-admitido = { $campo }: on the { $modelo } it cannot be left empty (the router would keep what it has)
motivo-id-no-coincide = the request's identifier does not match the item's
motivo-instancia-cambiada = item { $instancia } is no longer the same as when the change was prepared: nothing is written, so as not to touch another one
motivo-sin-valor-anterior = the current value of a field cannot be read; without the previous value the change could not be undone
motivo-valor-enmascarado = a masked value cannot be written to the router
motivo-nueva-no-aparece = the new item does not appear
motivo-nueva-sin-valores = the new item does not have the values written
motivo-nuevas-varias = { $n } new items appear and it is not known which one belongs to this change; nothing is deleted
motivo-nueva-existe = the new item still exists
motivo-sigue-existiendo = the item still exists
motivo-ya-no-existe = the item no longer exists
motivo-regla-no-aplicada = the router stores the rule but does not apply it
motivo-bloqueada-catalogo = the panel does not write with this function
motivo-es-lectura = that function only reads
motivo-sin-pagina = the catalogue does not say which page writes that function

## Valores especiales (hora, DHCP, ranuras)
motivo-hora-no-vale = “{ $valor }” is not a date and time (YYYY-MM-DD HH:MM) or a number of seconds
motivo-opcion-dhcp-codigo = “{ $valor }” is not an option code (0 to { $max })
motivo-ranura-solo-editar = the group's reserved IPs can only be changed when editing it
motivo-ranura-sin-ip = the new reservation's IP is missing
motivo-ranura-llena = there is no free slot left for another reserved IP ({ $n } used)
motivo-falta-parametro = the request is missing a field the read needs

## Usuarios del router
motivo-interno = internal panel error (the details are in its log)
motivo-usuario-contrasena = the user's password is not valid
motivo-usuario-nuevo-no-aparece = the new user does not appear
motivo-usuario-nuevo-existe = the new user still exists
motivo-usuario-sigue = the user still exists
motivo-usuario-ya-no-existe = the user no longer exists

## Cortafuegos
motivo-valor-campo = { $campo }: invalid value
motivo-regla-no-es-del-panel = the rule is no longer the panel's (it is gone or has another fingerprint): it is not deleted, so as not to touch another one
motivo-filtro-sin-numero = the rule's filter has no numeric identifier: it is not deleted
motivo-regla-otro-filtro = the rule is no longer in the filter where it was created: it is not deleted, so as not to touch another one
motivo-baja-sin-filtro = the rule's filter is gone: the deletion removed more than it should
motivo-baja-de-mas = other rules of the filter are missing: the deletion removed more than it should
motivo-regla-sigue = the rule still exists
motivo-sin-internet = it is not known which connection is the internet one
motivo-sin-filtro-internet = the firewall has no inbound filter for the internet connection
motivo-solo-sin-ping = this function only writes the panel's “no ping” rule
motivo-regla-en-filtro-internet = the rule goes in the inbound filter of the internet connection
motivo-regla-nueva-no-aparece = the new rule does not appear
motivo-reglas-nuevas-varias = { $n } new rules appear and it is not known which one belongs to this change; nothing is deleted
motivo-regla-nueva-existe = the new rule still exists
motivo-regla-ya-no-existe = the rule no longer exists
motivo-filtro-no-reescribible = the filter cannot be written back as it is: it is left alone
motivo-no-es-del-editor = it is not a firewall editor request
motivo-regla-no-esta = the rule is no longer on the router: nothing is written
motivo-filtro-no-esta = the filter is no longer on the router: nothing is written
motivo-regla-cambiada = the rule is no longer the same on the router: nothing is written
motivo-filtro-cambiado = the filter is no longer the same on the router: nothing is written
motivo-regla-no-reescribible = the rule cannot be written back as it is: it is left alone
motivo-regla-cambia-filtro = a rule cannot move to another filter: delete it and create it in the other one
motivo-filtro-version = a filter with rules cannot change IP version
motivo-filtro-con-reglas = the filter has rules: it can only be deleted when empty
motivo-regla-otros-valores = the rule does not have the expected values
motivo-filtro-nuevo-no-aparece = the new filter does not appear
motivo-filtros-nuevos-varios = { $n } new filters appear and it is not known which one belongs to this change; nothing is deleted
motivo-filtro-nuevo-existe = the new filter still exists
motivo-filtro-sigue = the filter still exists
motivo-filtros-baja-de-mas = other filters are missing: the deletion removed more than it should
motivo-filtro-otros-valores = the filter does not have the expected values
motivo-filtro-ya-no-existe = the filter no longer exists

## Escrituras sin respuesta y deshacer
motivo-sigue-como-antes = the router still has the previous values: it was not applied
motivo-otros-valores = the router shows other values
motivo-ya-deshecho = this change has already been undone (change { $deshecho_por })
motivo-cambio-no-existe = the change does not exist
motivo-solo-aplicado = only an applied change can be undone
motivo-sin-deshacer = this change cannot be undone (it is an action or the previous values are unknown)

## Aplicación y reversión
motivo-creada-desconocida = it is not known which item was created; check the list on the router
motivo-reversion-no-verificada = the router does not show the rollback
motivo-reversion-rechazada = the router rejected the rollback
motivo-sin-pasos = the change has no steps
motivo-accion-sola = an action has to go on its own (it could not be reverted if another step failed)
motivo-retomando = the panel is still resuming pending changes; try again
motivo-interrumpida = applying the change was interrupted
motivo-sondeo-ocupado = the panel could not pause its reads in time; nothing has been written

## Consultas y cola
motivo-no-es-lista = that function has no list of items
motivo-router-cambiado = step { $n }: the router has changed since the change was reviewed

## Red del router
motivo-deteccion-descartada = a change is in progress: the network will be detected again later
