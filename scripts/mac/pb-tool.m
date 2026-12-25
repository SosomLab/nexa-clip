// pb-tool — 이름 붙은(전용) 파스텔보드를 다루는 시험 도구(12-26 · scripts/mac-clip-e2e.sh가 clang으로 빌드해 쓴다).
// 시스템 클립보드(general)는 다루지 않는다 — 이름을 반드시 받는다.
//   owner <이름> <지연초> <수명초> <글>   글·HTML을 **지연 제공**으로 올린다(청할 때마다 <지연초> 뒤에 준다 · 청한 타입을 출력)
//   write <이름> <글>                     글을 바로 올린다
//   files <이름> <타입> <파일> [<타입> <파일>…]   파일 내용을 그 타입으로 바로 올린다(그림 등)
//   png <이름> <가로> <세로>              그 크기의 그림을 만들어 PNG와 TIFF로 바로 올린다(화면 캡처 흉내)
//   watch <이름> <초>                     번호가 바뀔 때마다 "change <번호> <시각>"을 출력
//   release <이름>                        파스텔보드를 서버에서 지운다
#import <AppKit/AppKit.h>

static NSString *hms(void) {
    NSDateFormatter *f = [NSDateFormatter new];
    f.dateFormat = @"HH:mm:ss.SSS";
    return [f stringFromDate:[NSDate date]];
}

@interface Lazy : NSObject <NSPasteboardItemDataProvider>
@property double delay;
@property(copy) NSString *text;
@end
@implementation Lazy
- (void)pasteboard:(NSPasteboard *)pb item:(NSPasteboardItem *)item provideDataForType:(NSString *)type {
    printf("ask %s %s\n", type.UTF8String, hms().UTF8String);
    fflush(stdout);
    usleep((useconds_t)(self.delay * 1e6));
    NSString *s = [type isEqualToString:@"public.html"] ? [NSString stringWithFormat:@"<b>%@</b>", self.text] : self.text;
    [item setData:[s dataUsingEncoding:NSUTF8StringEncoding] forType:type];
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc < 3) return 2;
        NSString *mode = @(argv[1]);
        if ([@(argv[2]) length] == 0) return 2;
        NSPasteboard *pb = [NSPasteboard pasteboardWithName:@(argv[2])];
        if ([mode isEqualToString:@"owner"] && argc >= 6) {
            Lazy *p = [Lazy new];
            p.delay = atof(argv[3]);
            p.text = @(argv[5]);
            [pb clearContents];
            NSPasteboardItem *item = [NSPasteboardItem new];
            [item setDataProvider:p forTypes:@[ @"public.utf8-plain-text", @"public.html" ]];
            [pb writeObjects:@[ item ]];
            printf("offered %ld %s\n", (long)pb.changeCount, hms().UTF8String);
            fflush(stdout);
            [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:atof(argv[4])]];
        } else if ([mode isEqualToString:@"clear"]) {
            [pb clearContents];   // 비우기만 — 표현 0개(비밀번호 앱의 자동 비우기 등)
        } else if ([mode isEqualToString:@"write"] && argc >= 4) {
            [pb clearContents];
            [pb setData:[@(argv[3]) dataUsingEncoding:NSUTF8StringEncoding] forType:@"public.utf8-plain-text"];
        } else if ([mode isEqualToString:@"files"] && argc >= 5) {
            [pb clearContents];
            NSPasteboardItem *item = [NSPasteboardItem new];
            for (int i = 3; i + 1 < argc; i += 2) {
                NSData *d = [NSData dataWithContentsOfFile:@(argv[i + 1])];
                if (!d) return 3;
                [item setData:d forType:@(argv[i])];
            }
            [pb writeObjects:@[ item ]];
        } else if ([mode isEqualToString:@"png"] && argc >= 5) {
            int w = atoi(argv[3]), h = atoi(argv[4]);
            NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h
                bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace
                bytesPerRow:w * 4 bitsPerPixel:32];
            if (!rep) return 3;
            unsigned char *px = rep.bitmapData;
            unsigned int seed = 12345;
            for (int y = 0; y < h; y++) {
                for (int x = 0; x < w; x++) {
                    unsigned char *p = px + (size_t)(y * w + x) * 4;
                    seed = seed * 1103515245u + 12345u;
                    // 밝은 바탕에 글줄 같은 띠 — 화면 캡처처럼 어느 정도만 압축된다.
                    BOOL ink = (y / 40) % 3 != 0 && y % 3 == 0 && (seed >> 16) % 3 == 0;
                    p[0] = p[1] = p[2] = ink ? (unsigned char)((seed >> 8) % 90) : 245;
                    p[3] = 255;
                }
            }
            [pb clearContents];
            NSPasteboardItem *item = [NSPasteboardItem new];
            [item setData:[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}] forType:@"public.png"];
            [item setData:[rep TIFFRepresentation] forType:@"public.tiff"];
            [pb writeObjects:@[ item ]];
        } else if ([mode isEqualToString:@"watch"] && argc >= 4) {
            NSInteger last = pb.changeCount;
            NSDate *until = [NSDate dateWithTimeIntervalSinceNow:atof(argv[3])];
            while ([until timeIntervalSinceNow] > 0) {
                NSInteger now = pb.changeCount;
                if (now != last) {
                    printf("change %ld %s\n", (long)now, hms().UTF8String);
                    fflush(stdout);
                    last = now;
                }
                usleep(5000);
            }
        } else if ([mode isEqualToString:@"release"]) {
            [pb releaseGlobally];
        } else {
            return 2;
        }
    }
    return 0;
}
