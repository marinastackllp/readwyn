// The Dock tile plug-in of Readwyn. The Dock loads it at login, or when the user adds
// Readwyn to the Dock, and keeps it while the app is closed. It shows the app icon of
// the accent that the user chose last.
//
// - At load, it reads the accent from ~/Library/Application Support/readwyn/settings.json
//   (the key "accent" of "appearance"). A settings file of an older version has a
//   top-level "theme"; each old theme maps to its accent.
// - While the app runs, the app posts the distributed notification
//   "com.readwyn.Readwyn.accent" with the accent id as its object on each accent change.
//   The plug-in shows that accent, so the Dock keeps it after the app quits.
// - Cobalt is the bundle icon of the app. Each other accent is the bundle icon of its
//   accent icon helper, ~/Library/Application Support/readwyn/Accent Icons/Readwyn
//   <Accent>.app, which the app makes on macOS 26 and later (docs/storage.md, "Accent
//   icons"). The system draws both in the current icon style (Default, Dark, Clear,
//   Tinted). The plug-in reads the folder of the app outside the App Sandbox: the build
//   for the Mac App Store has no plug-in.
// - The Dock tile is a picture: the plug-in draws the icon into a bitmap, and draws it
//   again when the icon style or the dark mode changes. It reads these global
//   preferences every 2 seconds: key-value observing missed the change back to the
//   Default style, which removes the key.
// - For Cobalt, or an accent without a helper, the tile shows the bundle icon.

#import <AppKit/AppKit.h>

static NSString *const ThemeChanged = @"com.readwyn.Readwyn.accent";
static NSString *const StyleKeys[] = {@"AppleIconAppearanceTheme", @"AppleInterfaceStyle"};

// The data folder of the app: ~/Library/Application Support/readwyn.
static NSString *AppFolder(void) {
    return [NSHomeDirectory() stringByAppendingPathComponent:@"Library/Application Support/readwyn"];
}

// The accent in the settings file of the app, or nil.
static NSString *StoredTheme(void) {
    NSString *path = [AppFolder() stringByAppendingPathComponent:@"settings.json"];
    NSData *data = [NSData dataWithContentsOfFile:path];
    if (data == nil) {
        return nil;
    }
    id settings = [NSJSONSerialization JSONObjectWithData:data options:0 error:NULL];
    if (![settings isKindOfClass:[NSDictionary class]]) {
        return nil;
    }
    id appearance = settings[@"appearance"];
    if ([appearance isKindOfClass:[NSDictionary class]]) {
        id accent = appearance[@"accent"];
        return [accent isKindOfClass:[NSString class]] ? accent : nil;
    }
    NSDictionary *oldThemes = @{
        @"daylight" : @"cobalt",
        @"polar" : @"mint",
        @"carbon" : @"ember",
        @"acid" : @"lime",
        @"rave" : @"magenta",
    };
    id theme = settings[@"theme"];
    return [theme isKindOfClass:[NSString class]] ? oldThemes[theme] : nil;
}

// The helper of `theme`, an accent id: "Readwyn Mint.app" for "mint". Nil for Cobalt, and
// for an id that is not lowercase letters only.
static NSString *HelperName(NSString *theme) {
    if (theme.length == 0 || [theme isEqualToString:@"cobalt"]) {
        return nil;
    }
    NSCharacterSet *letters = [NSCharacterSet characterSetWithRange:NSMakeRange('a', 26)];
    if ([theme rangeOfCharacterFromSet:letters.invertedSet].location != NSNotFound) {
        return nil;
    }
    return [NSString stringWithFormat:@"Readwyn %@.app", theme.capitalizedString];
}

// `icon` drawn now, in the current icon style, into a bitmap of `pixels` square. A tile
// with the icon itself stays empty in the Dark, Clear and Tinted styles; a tile with the
// bitmap shows it.
static NSImage *Snapshot(NSImage *icon, NSInteger pixels, NSSize size) {
    NSBitmapImageRep *bitmap = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
                                                                       pixelsWide:pixels
                                                                       pixelsHigh:pixels
                                                                    bitsPerSample:8
                                                                  samplesPerPixel:4
                                                                         hasAlpha:YES
                                                                         isPlanar:NO
                                                                   colorSpaceName:NSDeviceRGBColorSpace
                                                                      bytesPerRow:0
                                                                     bitsPerPixel:0];
    [NSGraphicsContext saveGraphicsState];
    [NSGraphicsContext setCurrentContext:[NSGraphicsContext graphicsContextWithBitmapImageRep:bitmap]];
    [icon drawInRect:NSMakeRect(0, 0, pixels, pixels)];
    [NSGraphicsContext restoreGraphicsState];
    NSImage *image = [[NSImage alloc] initWithSize:size];
    [image addRepresentation:bitmap];
    return image;
}

@interface ReadwynDockTilePlugIn : NSObject <NSDockTilePlugIn>
@property(nonatomic, strong) NSDockTile *tile;
@property(nonatomic, copy) NSString *theme;
@property(nonatomic, strong) NSArray *style;
@property(nonatomic, strong) NSTimer *timer;
@end

// The values of the global preferences that change how the system draws icons.
static NSArray *CurrentStyle(void) {
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    return @[
        [defaults stringForKey:StyleKeys[0]] ?: [NSNull null],
        [defaults stringForKey:StyleKeys[1]] ?: [NSNull null],
    ];
}

@implementation ReadwynDockTilePlugIn

- (void)setDockTile:(NSDockTile *)dockTile {
    NSDistributedNotificationCenter *center = [NSDistributedNotificationCenter defaultCenter];
    [center removeObserver:self name:ThemeChanged object:nil];
    [self.timer invalidate];
    self.timer = nil;
    self.tile = dockTile;
    if (dockTile == nil) {
        return;
    }
    [center addObserver:self
               selector:@selector(themeChanged:)
                   name:ThemeChanged
                 object:nil
     suspensionBehavior:NSNotificationSuspensionBehaviorDeliverImmediately];
    self.theme = StoredTheme();
    self.style = CurrentStyle();
    __weak ReadwynDockTilePlugIn *weakSelf = self;
    self.timer = [NSTimer scheduledTimerWithTimeInterval:2.0
                                                 repeats:YES
                                                   block:^(NSTimer *timer) {
                                                       (void)timer;
                                                       [weakSelf checkStyle];
                                                   }];
    [self show];
}

- (void)themeChanged:(NSNotification *)notification {
    id theme = notification.object;
    self.theme = [theme isKindOfClass:[NSString class]] ? theme : StoredTheme();
    [self show];
}

// The plug-in can see the change before this process draws icons in the new style, so
// it shows the icon now and again after 1 and 3 seconds.
- (void)checkStyle {
    NSArray *style = CurrentStyle();
    if ([style isEqualToArray:self.style]) {
        return;
    }
    self.style = style;
    __weak ReadwynDockTilePlugIn *weakSelf = self;
    for (NSNumber *delay in @[ @0.0, @1.0, @3.0 ]) {
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(delay.doubleValue * NSEC_PER_SEC)),
                       dispatch_get_main_queue(), ^{
                           [weakSelf show];
                       });
    }
}

// Shows the icon of the theme, or the bundle icon.
- (void)show {
    NSDockTile *tile = self.tile;
    if (tile == nil) {
        return;
    }
    NSImage *image = nil;
    NSString *helper = HelperName(self.theme);
    if (helper != nil) {
        // The app makes a helper complete in another folder, then renames it.
        NSString *path = [[AppFolder() stringByAppendingPathComponent:@"Accent Icons"]
            stringByAppendingPathComponent:helper];
        if ([[NSFileManager defaultManager] fileExistsAtPath:path]) {
            // 512 px covers the largest Dock tile on a Retina display.
            image = Snapshot([[NSWorkspace sharedWorkspace] iconForFile:path], 512, tile.size);
        }
    }
    if (image == nil) {
        tile.contentView = nil;
    } else {
        NSImageView *view = [NSImageView imageViewWithImage:image];
        view.frame = NSMakeRect(0, 0, tile.size.width, tile.size.height);
        view.imageScaling = NSImageScaleProportionallyUpOrDown;
        tile.contentView = view;
    }
    [tile display];
}

- (void)dealloc {
    [[NSDistributedNotificationCenter defaultCenter] removeObserver:self];
    [self.timer invalidate];
}

@end
