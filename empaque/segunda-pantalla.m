// Una pantalla de mentira que hace de proyector, para `probar-mac.sh`. Existe
// mientras el programa corre: matarlo es sacar el cable. Usa clases de
// CoreGraphics que Apple no documenta; no va en lo que se publica.
//   segunda-pantalla ancho alto
#import <AppKit/AppKit.h>

@interface CGVirtualDisplayMode : NSObject
- (instancetype)initWithWidth:(NSUInteger)w height:(NSUInteger)h refreshRate:(CGFloat)r;
@end
@interface CGVirtualDisplaySettings : NSObject
@property(retain, nonatomic) NSArray *modes;
@property(nonatomic) unsigned int hiDPI;
@end
@interface CGVirtualDisplayDescriptor : NSObject
@property(retain, nonatomic) dispatch_queue_t queue;
@property(retain, nonatomic) NSString *name;
@property(nonatomic) unsigned int maxPixelsWide, maxPixelsHigh, productID, vendorID, serialNum;
@property(nonatomic) CGSize sizeInMillimeters;
@end
@interface CGVirtualDisplay : NSObject
- (instancetype)initWithDescriptor:(CGVirtualDisplayDescriptor *)d;
- (BOOL)applySettings:(CGVirtualDisplaySettings *)s;
@property(readonly, nonatomic) unsigned int displayID;
@end

static id nueva(NSString *clase) {
  Class c = NSClassFromString(clase);
  if (!c) { printf("este sistema no tiene %s\n", clase.UTF8String); exit(1); }
  return [c alloc];
}

int main(int n, const char **v) {
  @autoreleasepool {
    if (n != 3) return 2;
    unsigned ancho = atoi(v[1]), alto = atoi(v[2]);
    [NSApplication sharedApplication];
    CGVirtualDisplayDescriptor *d = [nueva(@"CGVirtualDisplayDescriptor") init];
    d.queue = dispatch_get_main_queue();
    d.name = @"Proyector";
    d.maxPixelsWide = ancho;
    d.maxPixelsHigh = alto;
    d.sizeInMillimeters = CGSizeMake(ancho / 4.0, alto / 4.0);
    d.productID = 0x1234;
    d.vendorID = 0x3456;
    d.serialNum = 1;
    CGVirtualDisplay *p = [nueva(@"CGVirtualDisplay") initWithDescriptor:d];
    CGVirtualDisplaySettings *s = [nueva(@"CGVirtualDisplaySettings") init];
    s.hiDPI = 0;
    s.modes = @[ [nueva(@"CGVirtualDisplayMode") initWithWidth:ancho height:alto refreshRate:60] ];
    if (!p || ![p applySettings:s]) { printf("el sistema no quiso crear la pantalla\n"); return 1; }
    // Al lado de la otra, no con la misma imagen.
    CGDisplayConfigRef c;
    if (CGBeginDisplayConfiguration(&c) == kCGErrorSuccess) {
      CGConfigureDisplayMirrorOfDisplay(c, p.displayID, kCGNullDirectDisplay);
      CGConfigureDisplayOrigin(c, p.displayID, (int32_t)CGDisplayPixelsWide(CGMainDisplayID()), 0);
      CGCompleteDisplayConfiguration(c, kCGConfigureForSession);
    }
    printf("pantalla %u\n", p.displayID);
    fflush(stdout);
    [NSApp run];
    // ARC no la suelta antes de tiempo.
    NSLog(@"%@", p);
  }
}
