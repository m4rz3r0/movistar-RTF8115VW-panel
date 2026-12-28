# History of changes and revealed secrets.
historial-titulo = History
historial-vacio = No changes yet
historial-vacio-sub = Changes you make from the panel and secrets you reveal will show up here.
historial-pagina-vacia = There are no entries on this page.
historial-volver-recientes = Back to the newest
historial-paginas = History pages
historial-mas-recientes = ← Newer
historial-mas-antiguos = Older →
historial-pagina-de = Page { $pagina } of { $paginas } · { $total ->
    [one] { $total } entry
   *[other] { $total } entries
}
historial-sin-campos = No fields
historial-campos = { $n ->
    [one] { $n } field
   *[other] { $n } fields
}: { $nombres }
historial-instancia-sep = { " · " }instance { $i }
historial-instancia-par = { " " }(instance { $i })
historial-revelado-de = in
historial-revelado-campo = Shown: { $campo }
historial-revelado-clave = A password was shown
historial-tecnico = Technical details
historial-cambio-router = Router change
historial-clave-sin-leer = (the router won't let it be read)
historial-valor-anterior = { $campo }, previous value
historial-valor-nuevo = { $campo }, new value
historial-secreto = Secret
historial-creado = Created
historial-ultimo-estado = Last status change
historial-deshecho-por = Undone by
historial-deshace-a = Undoes
historial-deshacer = Undo
historial-deshacer-lector = { " " }change #{ $id }
historial-error-deshacer = Cannot undo: { $motivo }.
historial-pasos = { " · " }{ $n ->
    [one] { $n } step
   *[other] { $n } steps
}
historial-pasos-lista = Steps of the change
historial-paso-num = Step { $n }
historial-paso-pendiente = not applied
historial-paso-omitido = skipped
historial-paso-aplicando = applying
historial-paso-aplicado = applied
historial-paso-fallido = failed
historial-paso-revertido = reverted
historial-paso-cancelado = cancelled
# Notes and errors from the change manager: stored as keys in each
# installation's database and shown in the language of whoever views the
# History. Never rename or delete them (only change their text).
nota-paso = step { $n }: { $nota }
nota-paso-nombre = step { $n } ({ $nombre }): { $nota }
nota-desconocida = something did not go as expected (more under “Technical details”)
nota-verificacion-limitada = limited check: the router doesn't show the fields written
nota-reinicio-sin-respuesta = the router didn't answer the restart command
nota-sin-confirmar = the router didn't confirm the write
nota-releido-aplicada = read again: applied
nota-sin-campos-escritos = the router doesn't show the fields written
nota-sin-releer = it couldn't be read again either
nota-wan-caida = the internet connection was already down before the change: only whether the router answers is watched
nota-retomada = watching resumed after the panel restarted
nota-sin-vigilancia = applied without watching: it does not affect the panel's connection to the router
nota-vigilancia-terminada = { $usuario } ended the watch early
nota-cola-anterior-deshecho = not applied because the previous change was undone
nota-cola-anterior-no-aplicado = not applied because the previous change was not applied
nota-cola-router-cambiado = not applied: the router has changed since you reviewed it; prepare it again
nota-cola-no-preparado = not applied: it could not be prepared when its turn came
nota-cola-quitado = { $usuario } removed it from the queue
nota-cola-interrumpida = not applied: the panel stopped or restarted before its turn came
cambio-error-router = the router didn't make the change
cambio-error-verificacion = the router doesn't show the values written
cambio-error-preparar = the step couldn't be prepared
cambio-error-revertido = the previous values were put back
cambio-error-sin-revertir = the previous values couldn't be put back
cambio-error-sin-inversa = it can't be put back: the previous values aren't known
cambio-error-router-no-responde = the router stopped answering
vigilancia-terminar = All good, finish
vigilancia-terminando = Finishing…
cola-quitar = Remove from queue
cola-quitando = Removing…
cambio-terminar-no-vigila = That change is no longer being watched.
cambio-terminar-otro-usuario = Only whoever made the change can end its watch.
cambio-terminar-fallando = The router did not answer properly in the last check: wait until it recovers or the change undoes itself.
cambio-quitar-no-en-cola = That change is no longer waiting in the queue.
cambio-quitar-otro-usuario = Only whoever queued it can remove it.
cambio-error-internet-caida = the internet connection went down
cambio-error-reinicio-sin-vuelta = the router didn't come back after restarting within { $s } s
cambio-error-accion = an action can't be undone
cambio-error-interrumpido = interrupted by a panel restart before finishing
cambio-error-ningun-paso = no step was left applied
cambio-error-sin-pasos = interrupted: the change has no steps
cambio-error-no-aplicado = interrupted: the change wasn't left applied
cambio-error-reinicio-incierto = interrupted: it isn't known whether the router restarted
cambio-error-sin-respuesta-tras-panel = the router doesn't answer after the panel restarted
cambio-error-sin-comprobar = interrupted: it can't be checked how the router was left
cambio-error-antes-de-aplicar = interrupted before applying: the router has the previous values
cambio-error-sin-cambio = interrupted: the router doesn't show the change
cambio-error-paso-ilegible = the saved step can't be read

## Changes from when the panel managed the accounts of the router's web interface
# It no longer does, but the History stores these keys (and the `motivo-usuario-*`
# ones): never rename or delete them.
ajuste-seguridad-usuarios_router-titulo = Router web accounts
usuarios-router-error-protegido = This user is protected: it is the one the panel uses to log in to the router, or the operator's account. It cannot be deleted or changed from here.
usuarios-router-error-existe = The router already has a user with that name.
usuarios-router-error-nombre = The name must have 4 to 20 unaccented letters, digits or "_", with no spaces.
usuarios-router-error-no-existe = That user is no longer on the router: read the list again.
usuarios-router-error-en-curso = Another change is in progress on the router: wait for it to finish.
usuarios-router-error-rechazado = The router did not accept the change: the user stays as it was.
usuarios-router-error-no-entra = The router answered, but the user cannot log in with the new password. Try again or change it from the router's web interface.
usuarios-router-error-grupo = The user now logs in with the new password, but the router does not show the account type asked for. Read the list again.
usuarios-router-historial-nota = The new password is not stored in the panel: this change cannot be undone from here.
usuarios-router-error-uno-cada-vez = Users are deleted one at a time.
usuarios-router-error-nombre-baja = That name cannot be deleted from the panel: it contains ":" or control characters.
usuarios-router-error-grupo-sistema = That account type is the operator's: choose Administrator or User.
usuarios-router-error-grupo-no-valido = Choose an account type: Administrator or User.
usuarios-router-nota-revertido = The deleted user was created again with a new password that the panel does not store. On this router that account cannot log in to the web; if you need another password, delete it and create it again.
