//! Quién puede entrar desde la red: el PIN que se ve en el panel y los
//! aparatos que ya lo escribieron.

use std::time::{Duration, Instant};

/// Con tantos errores el PIN cambia y hay que esperar.
const MAX_ERRORES: u8 = 5;
/// La primera espera. Cada vez dura el doble.
const ESPERA: Duration = Duration::from_secs(30);
const MAX_ESPERA: Duration = Duration::from_secs(600);
/// Más aparatos que estos a la vez no hacen falta en un culto.
pub const MAX_APARATOS: usize = 5;

struct Aparato {
    clave: String,
    /// Cuántas páginas suyas están escuchando.
    abiertas: usize,
}

pub struct Puerta {
    pin: String,
    errores: u8,
    esperas: u32,
    cerrada_hasta: Option<Instant>,
    aparatos: Vec<Aparato>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entrada {
    /// La clave que el aparato guarda para no escribir el PIN otra vez.
    Pasa(String),
    Mal,
    /// Hubo muchos errores: segundos que faltan.
    Espera(u64),
    /// Ya hay demasiados aparatos.
    Llena,
}

/// Números al azar del sistema. Si no los hay, nadie entra.
fn azar() -> Option<[u8; 16]> {
    let mut b = [0; 16];
    getrandom::fill(&mut b).ok().map(|()| b)
}

fn pin_nuevo() -> String {
    // Sin azar queda vacío, y un PIN vacío no abre.
    azar().map(|b| format!("{:06}", u128::from_le_bytes(b) % 1_000_000)).unwrap_or_default()
}

impl Default for Puerta {
    fn default() -> Self {
        Self { pin: pin_nuevo(), errores: 0, esperas: 0, cerrada_hasta: None, aparatos: Vec::new() }
    }
}

impl Puerta {
    pub fn pin(&self) -> &str {
        &self.pin
    }

    pub fn entrar(&mut self, pin: &str, ahora: Instant) -> Entrada {
        if let Some(h) = self.cerrada_hasta {
            let falta = h.saturating_duration_since(ahora);
            if !falta.is_zero() {
                return Entrada::Espera(falta.as_secs() + 1);
            }
            self.cerrada_hasta = None;
        }
        if self.pin.is_empty() || pin.trim() != self.pin {
            self.errores += 1;
            if self.errores < MAX_ERRORES {
                return Entrada::Mal;
            }
            let espera = (ESPERA * 2u32.saturating_pow(self.esperas)).min(MAX_ESPERA);
            self.cerrada_hasta = Some(ahora + espera);
            (self.errores, self.esperas) = (0, (self.esperas + 1).min(10));
            self.pin = pin_nuevo();
            return Entrada::Espera(espera.as_secs());
        }
        if self.aparatos.len() >= MAX_APARATOS {
            // El que se fue deja su lugar.
            let Some(i) = self.aparatos.iter().position(|a| a.abiertas == 0) else { return Entrada::Llena };
            self.aparatos.remove(i);
        }
        let Some(b) = azar() else { return Entrada::Mal };
        let clave: String = b.iter().map(|b| format!("{b:02x}")).collect();
        self.errores = 0;
        self.aparatos.push(Aparato { clave: clave.clone(), abiertas: 0 });
        Entrada::Pasa(clave)
    }

    pub fn conoce(&self, clave: &str) -> bool {
        self.aparatos.iter().any(|a| a.clave == clave)
    }

    /// Una página suya empezó o dejó de escuchar.
    pub fn escucha(&mut self, clave: &str, si: bool) {
        if let Some(a) = self.aparatos.iter_mut().find(|a| a.clave == clave) {
            a.abiertas = if si { a.abiertas + 1 } else { a.abiertas.saturating_sub(1) };
        }
    }

    /// Cuántos aparatos hay conectados ahora.
    pub fn conectados(&self) -> usize {
        self.aparatos.iter().filter(|a| a.abiertas > 0).count()
    }

    pub fn espera(&self, ahora: Instant) -> bool {
        self.cerrada_hasta.is_some_and(|h| h > ahora)
    }

    /// Afuera todos, y el PIN de antes no sirve más.
    pub fn echar(&mut self) {
        *self = Self { esperas: self.esperas, cerrada_hasta: self.cerrada_hasta, ..Self::default() };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con_su_pin(p: &mut Puerta, ahora: Instant) -> Entrada {
        let pin = p.pin().to_owned();
        p.entrar(&pin, ahora)
    }

    fn otro(p: &Puerta) -> &'static str {
        if p.pin() == "000000" { "000001" } else { "000000" }
    }

    #[test]
    fn entra_con_el_pin_y_despues_con_su_clave() {
        let mut p = Puerta::default();
        assert!(p.pin().len() == 6 && p.pin().bytes().all(|b| b.is_ascii_digit()), "{}", p.pin());
        let ahora = Instant::now();
        assert_eq!(p.entrar(otro(&p), ahora), Entrada::Mal);
        assert_eq!(p.entrar("", ahora), Entrada::Mal);
        let Entrada::Pasa(clave) = con_su_pin(&mut p, ahora) else { panic!() };
        assert!(p.conoce(&clave) && clave.len() == 32);
        assert!(!p.conoce("") && !p.conoce(&clave[1..]));
        p.echar();
        assert!(!p.conoce(&clave), "desconectar los echa");
    }

    #[test]
    fn adivinar_no_sirve() {
        let mut p = Puerta::default();
        let mut ahora = Instant::now();
        let pin = p.pin().to_owned();
        for _ in 0..MAX_ERRORES - 1 {
            assert_eq!(p.entrar(otro(&p), ahora), Entrada::Mal);
        }
        assert_eq!(p.entrar(otro(&p), ahora), Entrada::Espera(30));
        assert_ne!(p.pin(), pin, "el PIN cambió");
        // Mientras espera, ni el bueno abre.
        assert!(matches!(con_su_pin(&mut p, ahora), Entrada::Espera(_)));
        ahora += Duration::from_secs(31);
        for _ in 0..MAX_ERRORES - 1 {
            assert_eq!(p.entrar(otro(&p), ahora), Entrada::Mal);
        }
        assert_eq!(p.entrar(otro(&p), ahora), Entrada::Espera(60), "cada vez más");
        // Desconectar a todos no acorta la espera.
        p.echar();
        assert!(matches!(con_su_pin(&mut p, ahora), Entrada::Espera(_)));
        ahora += Duration::from_secs(61);
        assert!(matches!(con_su_pin(&mut p, ahora), Entrada::Pasa(_)));
    }

    #[test]
    fn hay_lugar_para_cinco_y_el_que_se_va_lo_deja() {
        let mut p = Puerta::default();
        let ahora = Instant::now();
        let mut claves = Vec::new();
        for _ in 0..MAX_APARATOS {
            let Entrada::Pasa(c) = con_su_pin(&mut p, ahora) else { panic!() };
            p.escucha(&c, true);
            claves.push(c);
        }
        assert_eq!((p.conectados(), con_su_pin(&mut p, ahora)), (MAX_APARATOS, Entrada::Llena));
        p.escucha(&claves[2], false);
        assert!(matches!(con_su_pin(&mut p, ahora), Entrada::Pasa(_)));
        assert!(!p.conoce(&claves[2]) && p.conoce(&claves[0]));
    }
}
