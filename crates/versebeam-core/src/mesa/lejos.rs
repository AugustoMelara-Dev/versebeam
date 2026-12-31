//! Lo que se manda desde el celular. No toca lo que el operador tiene listo, ni
//! lo que está escribiendo, ni lo que está leyendo: su Enter sigue mandando lo
//! suyo.

use super::*;

impl Mesa {
    /// Pone eso en el proyector. El error dice por qué no salió.
    pub fn mandar_de_lejos(&mut self, mut l: Listo) -> Result<(), String> {
        if let Some(f) = self.falta(&l.cosa) {
            return Err(f);
        }
        if let Some(c) = self.letra_de(&l.cosa) {
            l.i = l.i.min(c.estrofas().len().saturating_sub(1));
        }
        let aviso = self.aviso.take();
        // Lo que falte (el nombre de la iglesia) lo dice el aviso: desde el
        // celular no se le abre nada encima al operador.
        let salio = self.poner(&l, &mut Vec::new());
        let dicho = std::mem::replace(&mut self.aviso, aviso);
        if !salio {
            return Err(dicho.map(|a| a.texto).unwrap_or_default());
        }
        self.anotar_por_donde_va(&l);
        self.recordar(l);
        Ok(())
    }
}
