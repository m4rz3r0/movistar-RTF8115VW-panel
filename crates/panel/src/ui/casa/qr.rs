//! Código QR (ISO/IEC 18004) en modo byte, con corrección media (M) y las
//! versiones 1 a 10: hasta 213 bytes, de sobra para «WIFI:…» con el nombre y
//! la contraseña más largos. Se dibuja en el navegador: la contraseña no
//! viaja a ningún sitio para hacerlo.

/// Por versión (1…10): octetos de corrección por bloque y, de cada grupo,
/// (bloques, octetos de datos por bloque).
const BLOQUES: [(usize, [(usize, usize); 2]); 10] = [
    (10, [(1, 16), (0, 0)]),
    (16, [(1, 28), (0, 0)]),
    (26, [(1, 44), (0, 0)]),
    (18, [(2, 32), (0, 0)]),
    (24, [(2, 43), (0, 0)]),
    (16, [(4, 27), (0, 0)]),
    (18, [(4, 31), (0, 0)]),
    (22, [(2, 38), (2, 39)]),
    (22, [(3, 36), (2, 37)]),
    (26, [(4, 43), (1, 44)]),
];

/// Centros de las marcas de alineación de cada versión.
const ALINEACION: [&[usize]; 10] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
];

/// La cuadrícula: `lado` × `lado`, `true` es oscuro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Qr {
    lado: usize,
    oscuro: Vec<bool>,
}

/// Producto en GF(256) con el polinomio 0x11D.
fn por(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        a = (a << 1) ^ if a & 0x80 != 0 { 0x1D } else { 0 };
        b >>= 1;
    }
    r
}

/// Los `n` octetos de corrección Reed-Solomon de `datos`.
fn correccion(datos: &[u8], n: usize) -> Vec<u8> {
    // Generador ∏(x − 2^i), sin el coeficiente mayor (1).
    let mut gen_ = vec![0u8; n];
    gen_[n - 1] = 1;
    let mut raiz = 1;
    for _ in 0..n {
        for j in 0..n {
            gen_[j] = por(gen_[j], raiz) ^ gen_.get(j + 1).copied().unwrap_or(0);
        }
        raiz = por(raiz, 2);
    }
    let mut resto = vec![0u8; n];
    for d in datos {
        let f = d ^ resto.remove(0);
        resto.push(0);
        for (r, g) in resto.iter_mut().zip(&gen_) {
            *r ^= por(*g, f);
        }
    }
    resto
}

/// Los octetos del símbolo de la versión `v`: cabecera, datos, relleno y
/// corrección, con los bloques entrelazados.
fn octetos(texto: &[u8], v: usize) -> Vec<u8> {
    let (ec, grupos) = BLOQUES[v - 1];
    let capacidad: usize = grupos.iter().map(|(n, d)| n * d).sum();
    let mut bits: Vec<bool> = Vec::with_capacity(capacidad * 8);
    let mut poner = |valor: usize, n: usize| {
        bits.extend((0..n).rev().map(|i| valor >> i & 1 == 1));
    };
    poner(0b0100, 4);
    poner(texto.len(), if v < 10 { 8 } else { 16 });
    for b in texto {
        poner(usize::from(*b), 8);
    }
    let cierre = (capacidad * 8 - bits.len()).min(4);
    bits.resize(bits.len() + cierre, false);
    bits.resize(bits.len().next_multiple_of(8), false);
    let mut datos: Vec<u8> = bits
        .chunks(8)
        .map(|c| c.iter().fold(0, |a, b| a << 1 | u8::from(*b)))
        .collect();
    let relleno = [0xEC, 0x11].into_iter().cycle();
    datos.extend(relleno.take(capacidad - datos.len()));

    let mut bloques: Vec<&[u8]> = Vec::new();
    let mut resto = datos.as_slice();
    for (n, d) in grupos {
        for _ in 0..n {
            let (b, r) = resto.split_at(d);
            bloques.push(b);
            resto = r;
        }
    }
    let correcciones: Vec<Vec<u8>> = bloques.iter().map(|b| correccion(b, ec)).collect();
    let largo = bloques.iter().map(|b| b.len()).max().unwrap_or(0);
    (0..largo)
        .flat_map(|i| bloques.iter().filter_map(move |b| b.get(i).copied()))
        .chain((0..ec).flat_map(|i| correcciones.iter().map(move |c| c[i])))
        .collect()
}

/// `valor` con su resto BCH (`grado` bits, polinomio `gen_`).
fn bch(valor: u32, grado: u32, gen_: u32) -> u32 {
    let mut r = valor << grado;
    while r != 0 && r.ilog2() >= grado {
        r ^= gen_ << (r.ilog2() - grado);
    }
    valor << grado | r
}

fn mascara(m: usize, x: usize, y: usize) -> bool {
    match m {
        0 => (x + y).is_multiple_of(2),
        1 => y.is_multiple_of(2),
        2 => x.is_multiple_of(3),
        3 => (x + y).is_multiple_of(3),
        4 => (x / 3 + y / 2).is_multiple_of(2),
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3).is_multiple_of(2),
        _ => ((x + y) % 2 + x * y % 3).is_multiple_of(2),
    }
}

impl Qr {
    /// El QR de `texto`; `None` si no cabe.
    pub fn de(texto: &str) -> Option<Qr> {
        let texto = texto.as_bytes();
        let v = (1..=10).find(|v| {
            let datos: usize = BLOQUES[v - 1].1.iter().map(|(n, d)| n * d).sum();
            texto.len() + if *v < 10 { 2 } else { 3 } <= datos
        })?;
        let (base, fija) = Qr::fijas(v);
        let datos = octetos(texto, v);
        (0..8)
            .map(|m| base.con_datos(&fija, &datos, m))
            .min_by_key(Qr::penalizacion)
    }

    pub fn lado(&self) -> usize {
        self.lado
    }

    pub fn oscuro(&self, x: usize, y: usize) -> bool {
        self.oscuro[y * self.lado + x]
    }

    /// El trazado SVG de los cuadros oscuros, uno por tramo de cada fila.
    pub fn trazado(&self) -> String {
        let mut d = String::new();
        for y in 0..self.lado {
            let mut x = 0;
            while x < self.lado {
                let desde = x;
                while x < self.lado && self.oscuro(x, y) {
                    x += 1;
                }
                if x > desde {
                    let n = x - desde;
                    d.push_str(&format!("M{desde} {y}h{n}v1h-{n}z"));
                }
                x += 1;
            }
        }
        d
    }

    /// Las marcas fijas de la versión `v` y qué cuadros no son de datos.
    fn fijas(v: usize) -> (Qr, Vec<bool>) {
        let lado = 17 + 4 * v;
        let mut q = Qr {
            lado,
            oscuro: vec![false; lado * lado],
        };
        let mut fija = vec![false; lado * lado];
        let mut poner = |x: usize, y: usize, o: bool| {
            q.oscuro[y * lado + x] = o;
            fija[y * lado + x] = true;
        };
        for i in 0..lado {
            poner(i, 6, i % 2 == 0);
            poner(6, i, i % 2 == 0);
        }
        // Las tres esquinas, con su margen y el hueco del formato.
        for (ex, ey) in [(0, 0), (lado - 8, 0), (0, lado - 8)] {
            for dy in 0..8 {
                for dx in 0..8 {
                    let (x, y) = (ex + dx, ey + dy);
                    let cx = if ex == 0 { 3 } else { 4 };
                    let cy = if ey == 0 { 3 } else { 4 };
                    let d = dx.abs_diff(cx).max(dy.abs_diff(cy));
                    poner(x, y, d != 2 && d < 4);
                }
            }
        }
        for i in 0..9 {
            if i != 6 {
                poner(8, i, false);
                poner(i, 8, false);
            }
        }
        for i in 0..8 {
            poner(lado - 1 - i, 8, false);
            poner(8, lado - 1 - i, i == 7);
        }
        let centros = ALINEACION[v - 1];
        for (i, cy) in centros.iter().enumerate() {
            for (j, cx) in centros.iter().enumerate() {
                let ultimo = centros.len() - 1;
                if matches!((i, j), (0, 0)) || (i, j) == (0, ultimo) || (i, j) == (ultimo, 0) {
                    continue;
                }
                for dy in 0..5usize {
                    for dx in 0..5usize {
                        let d = dx.abs_diff(2).max(dy.abs_diff(2));
                        poner(cx + dx - 2, cy + dy - 2, d != 1);
                    }
                }
            }
        }
        if v >= 7 {
            let bits = bch(v as u32, 12, 0x1F25);
            for i in 0..18 {
                let o = bits >> i & 1 == 1;
                poner(lado - 11 + i % 3, i / 3, o);
                poner(i / 3, lado - 11 + i % 3, o);
            }
        }
        (q, fija)
    }

    /// Con los datos en su recorrido, la máscara `m` y su formato.
    fn con_datos(&self, fija: &[bool], datos: &[u8], m: usize) -> Qr {
        let mut q = self.clone();
        let lado = self.lado;
        let mut i = 0;
        let mut sube = true;
        for derecha in (1..lado).rev().step_by(2) {
            // La columna 6 es de sincronía: las de su izquierda se corren.
            let derecha = if derecha <= 6 { derecha - 1 } else { derecha };
            for paso in 0..lado {
                let y = if sube { lado - 1 - paso } else { paso };
                for x in [derecha, derecha - 1] {
                    if fija[y * lado + x] {
                        continue;
                    }
                    let bit = datos.get(i / 8).is_some_and(|b| b >> (7 - i % 8) & 1 == 1);
                    q.oscuro[y * lado + x] = bit ^ mascara(m, x, y);
                    i += 1;
                }
            }
            sube = !sube;
        }
        // Formato: corrección M (00) y máscara.
        let bits = bch(m as u32, 10, 0x537) ^ 0x5412;
        let mut poner = |x: usize, y: usize, i: usize| {
            q.oscuro[y * lado + x] = bits >> i & 1 == 1;
        };
        for i in 0..15 {
            match i {
                0..=5 => poner(8, i, i),
                6 | 7 => poner(8, i + 1, i),
                8 => poner(7, 8, i),
                _ => poner(14 - i, 8, i),
            }
            if i < 8 {
                poner(lado - 1 - i, 8, i);
            } else {
                poner(8, lado - 15 + i, i);
            }
        }
        q
    }

    /// Lo mal que se lee (las cuatro reglas de la norma): menos es mejor.
    fn penalizacion(&self) -> usize {
        let n = self.lado;
        let mut total = 0;
        for traspuesta in [false, true] {
            let ver = |a: usize, b: usize| {
                if traspuesta {
                    self.oscuro(b, a)
                } else {
                    self.oscuro(a, b)
                }
            };
            for b in 0..n {
                let mut seguidos = 1;
                for a in 1..=n {
                    if a < n && ver(a, b) == ver(a - 1, b) {
                        seguidos += 1;
                        continue;
                    }
                    if seguidos >= 5 {
                        total += seguidos - 2;
                    }
                    seguidos = 1;
                }
                // 1011101 con cuatro claros a un lado.
                const MARCA: [bool; 7] = [true, false, true, true, true, false, true];
                for a in 0..=n - 7 {
                    let claros = |de: isize| {
                        (de..de + 4).all(|i| usize::try_from(i).is_ok_and(|i| i < n && !ver(i, b)))
                    };
                    if (0..7).all(|i| ver(a + i, b) == MARCA[i])
                        && (claros(a as isize - 4) || claros(a as isize + 7))
                    {
                        total += 40;
                    }
                }
            }
        }
        for y in 1..n {
            for x in 1..n {
                let o = self.oscuro(x, y);
                if o == self.oscuro(x - 1, y)
                    && o == self.oscuro(x, y - 1)
                    && o == self.oscuro(x - 1, y - 1)
                {
                    total += 3;
                }
            }
        }
        let oscuros = self.oscuro.iter().filter(|o| **o).count();
        total + (oscuros * 20).abs_diff(n * n * 10) / (n * n) * 10
    }
}
