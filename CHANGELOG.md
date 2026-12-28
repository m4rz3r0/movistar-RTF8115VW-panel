# Cambios

## 1.5.1

El panel comprueba juntos el modelo y el firmware. La contraseña del router solo se envía al navegador cuando pulsas el ojo y has confirmado tu identidad hace poco.

### Al actualizar
- Si confirmaste manualmente un firmware, vuelve a confirmarlo en «Conexión con el router». Las combinaciones ya probadas no necesitan este paso.

### Corregido
- Cambiar de modelo ya no conserva el permiso para modificar ajustes de otro router con la misma versión de firmware.
- El asistente indica dónde encontrar el código de instalación y muestra los cuatro pasos en dos filas en pantallas pequeñas.
- Los interruptores son más fáciles de pulsar y el menú inferior deja espacio para el control que recibe el foco.

## 1.5.0

Más seguro al cambiar cosas en el router, y sin la gestión de sus cuentas, que no servía.

### Añadido
- Apagar el reparto de direcciones (DHCP) o cambiar el DNS que reciben los dispositivos avisa antes: si algo sale mal se nota más tarde, y el panel no puede comprobarlo.

### Cambiado
- La contraseña del router solo se puede cambiar desde aquí si está probado en ese modelo. Todavía no lo está en ninguno: se cambia en la web del router y después se escribe la nueva en el panel.

### Arreglado
- Si el panel se reiniciaba mientras vigilaba un cambio y el router tardaba en contestar, dejaba de vigilarlo. Ahora espera al router y, si hace falta, vuelve a lo de antes.
- Una respuesta del router mal hecha podía cerrar el panel entero.

### Quitado
- «Cuentas de la web del router», en Seguridad. La web solo deja entrar a la cuenta 1234, así que las demás no servían. Lo que se hizo con ellas sigue en el Historial, pero ya no se puede deshacer desde el panel.

## 1.4.2

Las frases del panel, mejor escritas.

### Cambiado
- Los avisos dicen qué pasa y qué se puede hacer: «No hay conexión con casa», «No hay internet», «La sesión ha caducado. Vuelve a entrar».
- Si un ajuste se ve pero todavía no se puede cambiar desde aquí, se dice claramente.
- En Gráficas, «Clientes» pasa a llamarse «Dispositivos», como en el resto del panel.

### Arreglado
- Varios avisos te mandaban a «Configuración del router», que ya no existe. Ahora dicen dónde está: Ajustes → Conexión con el router.
- «A la 01:05», y no «a las 01:05».

## 1.4.1

Icono nuevo.

### Cambiado
- El mismo pulpo, ahora con un cable de red en la mano en vez de un enchufe.

## 1.4.0

Primera versión en un paquete de FreeBSD, con todos sus ficheros. El panel funciona igual, y los usuarios, el historial y la contraseña del router siguen donde estaban.

### Añadido
- El paquete de FreeBSD: el programa, su web, el servicio, la rotación del registro y el icono.

### Cambiado
- El archivo de FreeBSD de GitHub trae cada fichero en su sitio: se instala con una sola orden.
- La instalación en una jail se explica en una guía breve, en vez de hacerla un guion.

### Seguridad
- `/salud` solo dice la versión a quien pregunta desde el propio equipo.

### Quitado
- Los guiones de FreeBSD: compilar, empaquetar, publicar e instalar, con su configuración y sus pruebas.

Se puede volver a la 1.3.0: la base de datos no cambia.

## 1.3.0

La casa en la portada y lo de cada día a un toque: pasar la wifi, abrir un puerto, ver por qué va lento y reiniciar.

### Añadido
- **Portada**
  - Una frase dice si todo va bien, y un dibujo enseña el camino de internet a tu casa. Si algo falla, se ve dónde: la fibra, internet o el router.
  - Quién está conectado, con su dibujo y el nombre que le pongas. Los desconocidos salen como nuevos.
  - Los cortes de las últimas 24 horas.
- **Pasar la wifi**: un código QR para la visita y la contraseña para copiarla.
- **Abrir un puerto**: eliges el dispositivo y para qué es (Web, WireGuard, Minecraft, Plex, SSH, Steam).
- **¿Va lento?**: mide tu conexión con la casa y dice dónde está el problema.
- **Reiniciar**, con seguimiento hasta que vuelve. En el RTF8316VW aún no está probado, y lleva a la web del router.

### Cambiado
- Cinco secciones, abajo en el móvil. Cada ajuste en una línea, y lo avanzado, plegado.
- Si el router está apagado, el panel no responde o la sesión se ha cerrado, sale un aviso; antes se veía lo último como si fuera de ahora.
- En Mejoras ya no sale «Aplicado» si el router no deja hacer algún paso: se ve cuáles faltan.
- El navegador guarda las fuentes y el icono.
- Color frambuesa e icono nuevo, sin bordes ni cajas.

### Arreglado
- Leptos podía quitarle las cabeceras a una página mientras servía un fichero, y se quedaba sin responder hasta recargar. Medido: 3.501 páginas de 11.395 antes, 0 de 18.506 ahora.

### Quitado
- El actualizador de FreeBSD (`actualizar.sh`, su cron y el módulo `actualizador` de `install.sh`). La guía explica cómo instalar una versión a mano; el paquete no cambia.
- La firma minisign del paquete de Forgejo.
- Parámetros para unas recomendaciones que no llegaron, el selector de vista de la cabecera, y estilos y textos sin uso.
- Las pruebas de navegador en npm.

Los nombres de los dispositivos no impiden volver a la 1.2.0.
