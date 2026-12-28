-- Causa de cada corte: `wan` (la conexión a internet caída, como hasta
-- ahora), `sin_respuesta` (el router no contestaba al panel) o `reinicio`
-- (el router se reinició; `reinicio` guarda cuándo volvió a arrancar).
ALTER TABLE wan_events ADD COLUMN motivo TEXT NOT NULL DEFAULT 'wan'
    CHECK (motivo IN ('wan', 'sin_respuesta', 'reinicio'));
ALTER TABLE wan_events ADD COLUMN reinicio INTEGER;
