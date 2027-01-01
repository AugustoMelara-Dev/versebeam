// Usa el programa en una Mac como un operador: aprieta teclas de verdad y lee,
// en una foto de la pantalla, lo que ve la iglesia. No le pregunta nada a la app.
//   usar-mac <proceso> <carpeta de fotos> culto|volvio|sin-proyector|con-proyector|terminar
import AppKit
import Vision

let args = CommandLine.arguments
guard args.count == 4, let proceso = pid_t(args[1]) else { fatalError("el proceso, la carpeta y qué hacer") }
let carpeta = args[2]
var mal = 0

func espera(_ s: Double) { RunLoop.current.run(until: Date().addingTimeInterval(s)) }

func pantallas() -> Int {
  var n: UInt32 = 0
  CGGetActiveDisplayList(0, nil, &n)
  return Int(n)
}

/// Foto de una pantalla: 1 es la del panel y 2 la del proyector.
func foto(_ pantalla: Int, _ nombre: String) -> CGImage? {
  let ruta = "\(carpeta)/\(nombre).png"
  let p = Process()
  p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
  p.arguments = ["-x", "-D", String(pantalla), ruta]
  try? p.run()
  p.waitUntilExit()
  return NSImage(contentsOfFile: ruta)?.cgImage(forProposedRect: nil, context: nil, hints: nil)
}

/// Lo escrito en la foto, o «negro» si no tiene nada de luz.
func leer(_ foto: CGImage?) -> String {
  guard let foto else { return "sin foto" }
  let lado = 64
  var puntos = [UInt8](repeating: 0, count: lado * lado * 4)
  let c = CGContext(data: &puntos, width: lado, height: lado, bitsPerComponent: 8, bytesPerRow: lado * 4,
                    space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
  c.draw(foto, in: CGRect(x: 0, y: 0, width: lado, height: lado))
  let luz = stride(from: 0, to: puntos.count, by: 4).map { max(puntos[$0], puntos[$0 + 1], puntos[$0 + 2]) }.max() ?? 0
  if luz < 12 { return "negro" }
  let pedido = VNRecognizeTextRequest()
  pedido.recognitionLanguages = ["es-ES", "en-US"]
  pedido.recognitionLevel = .accurate
  try? VNImageRequestHandler(cgImage: foto).perform([pedido])
  return (pedido.results ?? []).compactMap { $0.topCandidates(1).first?.string }.joined(separator: " ")
}

func ok(_ que: String, _ bien: Bool, _ visto: String = "") {
  print("\(bien ? "ok  " : "MAL ") \(que)\(bien ? "" : ": \(visto)")")
  if !bien { mal += 1 }
}

/// Mira la pantalla hasta leer lo que se espera.
func seLee(_ que: String, en pantalla: Int, _ buscado: String, foto nombre: String, hasta: Double = 10) {
  let fin = Date().addingTimeInterval(hasta)
  var visto = ""
  repeat {
    visto = leer(foto(pantalla, nombre))
    if visto.range(of: buscado, options: [.regularExpression, .caseInsensitive, .diacriticInsensitive]) != nil { return ok(que, true) }
    espera(0.3)
  } while Date() < fin
  ok(que, false, visto)
}

let codigos: [Character: CGKeyCode] = [
  "j": 38, "n": 45, "h": 4, "s": 1, "a": 0, "l": 37, " ": 49,
  "0": 29, "1": 18, "2": 19, "3": 20, "4": 21, "5": 23, "6": 22, "7": 26, "8": 28, "9": 25,
]
let (enter, escape, abajo, f5, f8): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (36, 53, 125, 96, 100)
let z: CGKeyCode = 6

func tecla(_ k: CGKeyCode, _ con: CGEventFlags = []) {
  for baja in [true, false] {
    let e = CGEvent(keyboardEventSource: CGEventSource(stateID: .hidSystemState), virtualKey: k, keyDown: baja)!
    e.flags = con
    e.post(tap: .cghidEventTap)
    espera(0.03)
  }
}
func escribir(_ s: String) { for c in s { tecla(codigos[c]!) } }
func alFrente() {
  NSRunningApplication(processIdentifier: proceso)?.activate(options: [.activateAllWindows])
  espera(0.7)
}

let dos = pantallas() > 1
// Sin proyector, la proyección tapa esta misma pantalla.
let pared = dos ? 2 : 1
print("  pantallas: \(pantallas()); permiso para teclear: \(CGPreflightPostEventAccess())")
alFrente()

switch args[3] {
case "culto":
  if dos {
    seLee("al abrir, la iglesia no ve nada", en: pared, "^negro$", foto: "mac-al-abrir")
  } else {
    tecla(f5)
  }
  escribir("jn316"); tecla(enter)
  seLee("un versículo", en: pared, "de tal manera.*Juan 3.?16", foto: "mac-versiculo")
  if dos { _ = foto(1, "mac-panel") }
  tecla(abajo)
  seLee("el que sigue", en: pared, "Juan 3.?17", foto: "mac-sigue")
  tecla(f8)
  seLee("negro", en: pared, "^negro$", foto: "mac-negro")
  escribir("h61"); tecla(enter)
  seLee("un himno con su número", en: pared, "Santo.*61", foto: "mac-himno")
  if dos { _ = foto(1, "mac-himno-panel") }
  // Nadie toca nada: la estrofa cambia sola solo si la música corre.
  seLee("la letra pasa con la música", en: pared, "numeroso coro", foto: "mac-himno-solo", hasta: 75)
  tecla(f8)
  seLee("el negro saca la letra", en: pared, "^negro$", foto: "mac-negro-2")
  tecla(37, .maskControl)
  escribir("sal 23 1"); tecla(enter)
  seLee("otro libro", en: pared, "Jehov.*Salmos? 23.?1", foto: "mac-salmo")
case "volvio":
  seLee("la proyección vuelve con lo que estaba en vivo", en: pared, "Salmos? 23.?1", foto: "mac-volvio")
  if dos { seLee("el panel lo dice", en: 1, "se abri. de nuevo", foto: "mac-volvio-panel") }
  tecla(abajo)
  seLee("y el panel manda", en: pared, "Salmos? 23.?2", foto: "mac-volvio-sigue")
case "sin-proyector":
  seLee("el panel dice que se cortó el proyector", en: 1, "Se cort. el proyector", foto: "mac-sin-cable")
case "con-proyector":
  seLee("al volver el cable, la iglesia no ve nada", en: pared, "^negro$", foto: "mac-con-cable")
  tecla(f8, .maskShift)
  seLee("y «Volver» muestra lo que estaba", en: pared, "Salmos? 23.?2", foto: "mac-con-cable-vuelve")
  tecla(f8)
  seLee("el negro anda", en: pared, "^negro$", foto: "mac-negro-3")
  // El menú Edición tiene los mismos atajos: que no se los quede. En el programa
  // está solo el himno, y ⌘↓ lo prepara si sigue ahí.
  escribir("h61"); espera(0.5); tecla(37, .maskCommand); espera(0.5)
  tecla(escape); tecla(escape)
  tecla(z, .maskCommand); tecla(abajo, .maskCommand)
  espera(1)
  let sin = leer(foto(1, "mac-deshecho"))
  ok("⌘Z lo saca del programa", sin.contains("Nada listo"), sin)
  tecla(z, [.maskCommand, .maskShift]); tecla(abajo, .maskCommand)
  seLee("y ⇧⌘Z lo trae", en: 1, "Santo, santo, santo", foto: "mac-rehecho")
case "terminar":
  tecla(f8)
  seLee("el negro anda", en: pared, "^negro$", foto: "mac-negro-3")
  tecla(escape)
default:
  fatalError("no sé hacer \(args[3])")
}
exit(mal == 0 ? 0 : 1)
