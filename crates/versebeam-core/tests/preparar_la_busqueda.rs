//! Preparar una Biblia para buscar en ella no copia cada palabra: son más de
//! medio millón, y en una computadora cargada la Biblia elegida tardaba segundos
//! en ponerse. Se cuenta cuánta memoria se pide y no el tiempo, que depende de
//! la máquina. Va solo en su archivo: el contador es de todo el proceso.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use versebeam_core::Biblia;

struct Cuenta;
static PEDIDOS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: todo lo hace `System`; acá solo se cuenta.
unsafe impl GlobalAlloc for Cuenta {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        PEDIDOS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static MEMORIA: Cuenta = Cuenta;

#[test]
fn no_se_copia_cada_palabra() {
    let b = Biblia::incluida("rv1909").expect("viene con el programa");
    let cuantas: usize = b.escribir_texto().split_whitespace().count();
    let antes = PEDIDOS.load(Ordering::Relaxed);
    b.indice();
    let pedidos = PEDIDOS.load(Ordering::Relaxed) - antes;
    assert!(pedidos < cuantas / 2, "{pedidos} pedidos de memoria para {cuantas} palabras");
}
