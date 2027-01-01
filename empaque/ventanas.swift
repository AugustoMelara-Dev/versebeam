// Lo que `probar-mac.sh` le pregunta al sistema, sin permisos de accesibilidad.
//   swift empaque/ventanas.swift ver <proceso>      sus ventanas; falla si no se ve ninguna grande
//   swift empaque/ventanas.swift cerrar <proceso>   le pide que se cierre, como ⌘Q desde el Dock
import AppKit

let args = CommandLine.arguments
guard args.count == 3, let proceso = pid_t(args[2]) else { fatalError("ver o cerrar, y el proceso") }

if args[1] == "cerrar" {
  guard let app = NSRunningApplication(processIdentifier: proceso), app.terminate() else {
    print("el sistema no lo tiene por un programa abierto")
    exit(1)
  }
  exit(0)
}

let todas = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
var grandes = 0
for v in todas where (v[kCGWindowOwnerPID as String] as? NSNumber)?.int32Value == proceso {
  let m = v[kCGWindowBounds as String] as? [String: Double] ?? [:]
  let (ancho, alto) = (m["Width"] ?? 0, m["Height"] ?? 0)
  let seVe = (v[kCGWindowIsOnscreen as String] as? NSNumber)?.boolValue ?? false
  // El panel no se achica de 960 × 600.
  if seVe && ancho >= 900 && alto >= 500 { grandes += 1 }
  print("  ventana de \(Int(ancho))x\(Int(alto)) en \(Int(m["X"] ?? 0)),\(Int(m["Y"] ?? 0))\(seVe ? "" : ", escondida")")
}
exit(grandes > 0 ? 0 : 1)
