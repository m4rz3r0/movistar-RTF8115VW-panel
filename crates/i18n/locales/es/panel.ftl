# Ajustes del panel.
# Guardada en el Historial (router.ftl): no se renombra ni se borra.
panel-solo-lectura = Ahora no se pueden hacer cambios: este router (su modelo o su firmware) no se ha probado con el panel. Si es otro firmware de un modelo probado, confírmalo en Ajustes → Conexión con el router.

## Página
panel-titulo = Usuarios y aspecto
panel-guardar = Guardar
panel-guardado = Guardado.

## Panel
panel-panel = Panel
panel-idioma = Idioma por defecto
panel-idioma-navegador = El del navegador
panel-idioma-ayuda = Para quien no ha elegido idioma con el selector del menú, que es donde se cambia el tuyo.
panel-zona = Zona horaria
panel-zona-ayuda = La de las fechas y gráficas del panel. Península y Canarias cambian solas con el horario de verano; UTC y «Otra» son un desfase fijo.
panel-zona-peninsular = Península (hora de Madrid)
panel-zona-canarias = Canarias
panel-zona-utc = UTC
panel-zona-otra = Otra (UTC±HH:MM)
panel-zona-desfase = Desfase respecto a UTC

## Visualización
panel-vista = Visualización
panel-vista-ayuda = Cómo se ven las gráficas. Cada usuario elige el suyo.
panel-vista-modo = Modo de visualización
panel-vista-texto = Texto
panel-vista-texto-ayuda = Sin gráficos: los indicadores como una lista de nombre y valor, y el histórico en tablas con el último valor, el mínimo, la media y el máximo. Cómodo con lector de pantalla o en pantallas pequeñas.
panel-vista-grafica = Gráfica
panel-vista-grafica-ayuda = Las gráficas del histórico primero y a todo el ancho; los indicadores, más compactos y sin minigráfica.
panel-vista-mixto = Mixto
panel-vista-mixto-ayuda = Indicadores con su minigráfica de la última hora y, debajo, las gráficas del histórico. Es el que viene puesto.

## Tema
panel-tema = Tema
panel-tema-ayuda = Los colores del panel. Es tuyo: cada usuario del panel elige el suyo. Se aplica al momento.
panel-tema-elegir = Tema de los colores
panel-tema-automatico = Automático
panel-tema-automatico-ayuda = Claro u oscuro, el mismo que use tu sistema. Es el que viene puesto.
panel-tema-oscuro = Oscuro
panel-tema-oscuro-ayuda = Fondo oscuro y texto claro. Cansa menos la vista con poca luz.
panel-tema-claro = Claro
panel-tema-claro-ayuda = Fondo claro y texto oscuro. Se lee mejor con mucha luz.

## Usuarios
panel-usuarios = Quién entra en este panel
panel-usuarios-texto = Los usuarios con los que se entra en este panel, todos con los mismos permisos. También se gestionan con la orden panel user.
panel-usuario-tu = (tú)
panel-usuario-borrar = Borrar
panel-usuario-borrar-de = Borrar a { $usuario }
panel-usuario-no-borrar-tu = Es tu usuario: para borrarlo, entra con otro.
panel-usuario-no-borrar-ultimo = Es el único usuario: el panel se quedaría sin nadie que pueda entrar.
panel-usuario-contrasena = Cambiar la contraseña
panel-usuario-contrasena-de = Cambiar la contraseña de { $usuario }
panel-usuario-nuevo = Usuario nuevo del panel
panel-usuario-nombre = Nombre
panel-usuario-clave = Contraseña (al menos { $n } caracteres)
panel-usuario-crear = Crear el usuario del panel
panel-usuario-clave-nueva = Contraseña nueva (al menos { $n } caracteres)
panel-usuario-cambiar = Cambiar la contraseña
panel-usuario-cambiar-aviso-tuyo = Es tu usuario: se cerrarán tus sesiones en otros navegadores y dispositivos; en este sigues dentro.
panel-usuario-cambiar-aviso-otro = Se cerrarán las sesiones abiertas de { $usuario }: tendrá que entrar con la contraseña nueva.
panel-usuario-borrar-titulo = ¿Borrar a { $usuario } del panel?
panel-usuario-borrar-texto = { $usuario } dejará de poder entrar en este panel y se cerrarán sus sesiones. No se puede deshacer: para que vuelva a entrar, habrá que crear el usuario otra vez.
panel-usuario-borrar-router = El router no cambia: sus cuentas siguen igual.
panel-usuario-borrar-confirmar = Borrar a { $usuario }
panel-usuario-creado = Usuario { $usuario } creado: ya puede entrar en el panel.
panel-usuario-cambiada = Contraseña de { $usuario } cambiada.
panel-usuario-borrado = Usuario { $usuario } borrado del panel.
panel-cancelar = Cancelar

## Reautenticación
panel-reautenticar = Confirma que eres tú
panel-reautenticar-texto = Para esto hace falta la contraseña del panel. No se volverá a pedir en 5 minutos.
panel-reautenticar-contrasena = Contraseña del panel
panel-reautenticar-seguir = Seguir

## Errores
panel-error-contrasena = Contraseña del panel incorrecta.
panel-error-cambio-en-curso = Hay un cambio en curso en el router: espera a que termine para cambiar los datos con los que se entra en él.
panel-error-zona = Zona horaria no válida: elige una de la lista.
panel-error-usuario-existe = Ese usuario ya existe.
panel-error-usuario-no-existe = Ese usuario no existe.
panel-error-ultimo-usuario = No se puede borrar el último usuario del panel.
panel-error-usuario-propio = No puedes borrar tu propio usuario.
