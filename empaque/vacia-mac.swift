// Una ventana con una página vacía, en el mismo WebKit que usa Versebeam: dice
// en cuántos milisegundos se ve, y sale. Es para comparar con `--medir`.
import AppKit
import WebKit

let inicio = Date()
func van() -> Int { Int(Date().timeIntervalSince(inicio) * 1000) }

final class Oye: NSObject, WKScriptMessageHandler {
  func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) {
    if m.body as? String == "empieza" { empieza = van(); return }
    print("página vacía: ventana \(ventana) ms, empieza \(empieza) ms, se ve \(van()) ms")
    exit(0)
  }
}
var ventana = 0, empieza = 0
let app = NSApplication.shared
app.setActivationPolicy(.regular)
let conf = WKWebViewConfiguration()
let oye = Oye()
conf.userContentController.add(oye, name: "aviso")
let marco = NSRect(x: 0, y: 0, width: 1366, height: 768)
let w = NSWindow(contentRect: marco, styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
let pagina = WKWebView(frame: marco, configuration: conf)
w.contentView = pagina
w.makeKeyAndOrderFront(nil)
app.activate(ignoringOtherApps: true)
ventana = van()
pagina.loadHTMLString("""
<body style="background:#111;color:#fff">Hola<script>
const a = (x) => webkit.messageHandlers.aviso.postMessage(x);
a("empieza");
requestAnimationFrame(() => requestAnimationFrame(() => a("se ve")));
</script>
""", baseURL: nil)
DispatchQueue.main.asyncAfter(deadline: .now() + 30) { print("página vacía: no se vio en 30 s"); exit(0) }
app.run()
