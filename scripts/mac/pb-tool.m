// pb-tool — 이름 붙은(전용) 파스텔보드를 다루는 시험 도구(12-26 · scripts/mac-clip-e2e.sh가 clang으로 빌드해 쓴다).
// 시스템 클립보드(general)는 다루지 않는다 — 이름을 반드시 받는다.
//   owner <이름> <지연초> <수명초> <글>   글·HTML을 **지연 제공**으로 올린다(청할 때마다 <지연초> 뒤에 준다 · 청한 타입을 출력)
//   write <이름> <글>                     글을 바로 올린다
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
        } else if ([mode isEqualToString:@"write"] && argc >= 4) {
            [pb clearContents];
            [pb setData:[@(argv[3]) dataUsingEncoding:NSUTF8StringEncoding] forType:@"public.utf8-plain-text"];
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
