/** En una Mac las teclas se llaman distinto. */
export const MAC = /^Mac/.test(navigator.platform);
export const teclasDe = (texto: string) =>
  !MAC ? texto : texto.replace(/Ctrl (?=Espacio|Space)/g, "⌃ ").replace(/Ctrl /g, "⌘ ").replace(/Shift /g, "⇧ ").replace(/Alt /g, "⌥ ").replace(/\b(Supr|Del)$/, "⌫").replace(/^(⇧ )?(F\d)$/, "fn $1$2");
