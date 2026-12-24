// The Quick Look extension of Readwyn. It draws what crates/ryn-quicklook reads from
// a book file: the body of FinderQuickLook.dc.html. The bar above the view belongs to the
// system. All book logic is in the crate.
//
// The extension is a view (QLPreviewingController), not a data reply (QLPreviewProvider). A
// view draws the body of the board with the measures of the board and the bundled fonts,
// follows the appearance of the system without a new reply, and needs no WebKit. A data reply
// would be HTML with text from a file in it.
//
// The view draws the cover at 2:3, the rows of the details, and the first lines. The file
// name, the close and full-screen controls, the share button, and the open button are the
// bar of the panel: the system draws them.

#import <AppKit/AppKit.h>
#import <CoreText/CoreText.h>
#import <ImageIO/ImageIO.h>
#import <Quartz/Quartz.h>

#include "ryn_preview.h"

// The measures of the board, in points.
static const CGFloat kWidth = 720;    // .ql
static const CGFloat kPad = 28;       // .ql-b padding and gap
static const CGFloat kCoverWidth = 220;
static const CGFloat kMinCoverWidth = 96;
static const CGFloat kCoverPad = 14;  // .cover.blank
static const CGFloat kStackGap = 14;  // the gap of the column
static const CGFloat kRowGap = 4;     // .ql-m
static const CGFloat kLabelGap = 10;
static const CGFloat kRuleGap = 14;   // .ql-x padding-top
// The body is at least as high as the cover, and at most this high.
static const CGFloat kMaxBodyHeight = 640;
// The glyphs of the title stand this much higher in CoreText than on the board. The rect of
// the title moves, because a negative baseline offset does not move a line of a fixed height.
static const CGFloat kTitleDrop = 3;

// The most pixels of the longest side of a cover: three times the height of the box on a
// 2x screen, so that a wide page that fills the box by its height stays sharp.
static const int kCoverPixels = 1980;

static NSColor *colour(uint32_t rgb) {
    return [NSColor colorWithSRGBRed:((rgb >> 16) & 0xff) / 255.0
                               green:((rgb >> 8) & 0xff) / 255.0
                                blue:(rgb & 0xff) / 255.0
                               alpha:1];
}

// A bundled font by the name of its file (Contents/Resources/fonts/), else the font of the
// system: the view must draw also if a file is missing. Literata-Medium draws the title of a
// drawn cover, Literata-Regular the first lines, and Geist-Regular the other text. The fonts
// load from the bundle for this process (CTFontManagerCreateFontDescriptorFromData), so they
// do not reach the fonts of the system. A character that a font lacks, for example in Tamil,
// takes the fallback of the system.
static NSFont *font(NSString *name, CGFloat size) {
    static NSMutableDictionary<NSString *, id> *descriptors;
    static dispatch_once_t once;
    dispatch_once(&once, ^{
      descriptors = [NSMutableDictionary dictionary];
    });
    id descriptor = descriptors[name];
    if (!descriptor) {
        NSURL *url = [[NSBundle mainBundle] URLForResource:name withExtension:@"ttf" subdirectory:@"fonts"];
        NSData *data = url ? [NSData dataWithContentsOfURL:url] : nil;
        descriptor = data ? CFBridgingRelease(CTFontManagerCreateFontDescriptorFromData((__bridge CFDataRef)data)) : nil;
        descriptors[name] = descriptor ?: [NSNull null];
    }
    if (!descriptor || descriptor == [NSNull null]) {
        return [NSFont systemFontOfSize:size];
    }
    CTFontRef made = CTFontCreateWithFontDescriptor((__bridge CTFontDescriptorRef)descriptor, size, NULL);
    return CFBridgingRelease(made);
}

// A text as CSS sets it: each line is `height` high, with the glyphs in the middle of it.
// `drop` moves the glyphs: Chrome and CoreText round the middle of a line of a font in their
// own ways, and `drop` is what a capture measures against the board.
static NSAttributedString *styled(NSString *text, NSFont *face, CGFloat height, CGFloat drop, NSColor *ink) {
    NSMutableParagraphStyle *style = [[NSMutableParagraphStyle alloc] init];
    style.minimumLineHeight = height;
    style.maximumLineHeight = height;
    style.lineBreakMode = NSLineBreakByWordWrapping;
    style.baseWritingDirection = NSWritingDirectionNatural;
    CGFloat offset = (height - (face.ascender - face.descender)) / 2 - drop;
    return [[NSAttributedString alloc] initWithString:text
                                           attributes:@{
                                               NSFontAttributeName : face,
                                               NSForegroundColorAttributeName : ink,
                                               NSParagraphStyleAttributeName : style,
                                               NSBaselineOffsetAttributeName : @(offset),
                                           }];
}

static const NSStringDrawingOptions kDrawing =
    NSStringDrawingUsesLineFragmentOrigin | NSStringDrawingTruncatesLastVisibleLine;

static CGFloat textHeight(NSAttributedString *text, CGFloat width) {
    return ceil([text boundingRectWithSize:NSMakeSize(width, CGFLOAT_MAX) options:kDrawing context:nil].size.height);
}

// What the crate read, in the types of this side. The cover is decoded here, on the thread
// of the read.
@interface RWBook : NSObject
@property(copy) NSString *title;
@property(copy) NSString *author;
@property(copy) NSArray<NSArray<NSString *> *> *rows;
@property(copy) NSString *firstLines;
@property(nonatomic) CGImageRef cover;
@end

@implementation RWBook

- (void)setCover:(CGImageRef)cover {
    CGImageRetain(cover);
    CGImageRelease(_cover);
    _cover = cover;
}

- (void)dealloc {
    CGImageRelease(_cover);
}

static NSString *text(const char *value) {
    return value ? [NSString stringWithUTF8String:value] : nil;
}

// A small image of the cover, or NULL: a cover that does not decode gives the drawn cover.
static CGImageRef decode(const uint8_t *bytes, size_t length) {
    if (!bytes) {
        return NULL;
    }
    NSData *data = [NSData dataWithBytesNoCopy:(void *)bytes length:length freeWhenDone:NO];
    CGImageSourceRef source = CGImageSourceCreateWithData((__bridge CFDataRef)data, NULL);
    if (!source) {
        return NULL;
    }
    NSDictionary *options = @{
        (id)kCGImageSourceCreateThumbnailFromImageAlways : @YES,
        (id)kCGImageSourceCreateThumbnailWithTransform : @YES,
        (id)kCGImageSourceShouldCacheImmediately : @YES,
        (id)kCGImageSourceThumbnailMaxPixelSize : @(kCoverPixels),
    };
    CGImageRef image = CGImageSourceCreateThumbnailAtIndex(source, 0, (__bridge CFDictionaryRef)options);
    CFRelease(source);
    return image;
}

// Gives the crate the preferred languages of the extension once, before its first text.
static void setLanguages(void) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
      NSArray<NSString *> *languages = [NSLocale preferredLanguages];
      const char **tags = calloc(languages.count, sizeof(char *));
      for (NSUInteger i = 0; i < languages.count; i++) {
          tags[i] = languages[i].UTF8String;
      }
      ryn_preview_set_languages(tags, languages.count);
      free(tags);
    });
}

+ (instancetype)bookAtURL:(NSURL *)url {
    setLanguages();
    RynPreview *preview = ryn_preview_read(url.fileSystemRepresentation);
    if (!preview) {
        return nil;
    }
    RWBook *book = [[RWBook alloc] init];
    book.title = text(preview->title);
    book.author = text(preview->author);
    book.firstLines = text(preview->first_lines);
    NSMutableArray *rows = [NSMutableArray array];
    for (size_t i = 0; i < preview->row_count; i++) {
        [rows addObject:@[ text(preview->rows[i].label), text(preview->rows[i].value) ]];
    }
    book.rows = rows;
    CGImageRef cover = decode(preview->cover, preview->cover_len);
    book.cover = cover;
    CGImageRelease(cover);
    ryn_preview_free(preview);
    return book;
}

@end

// The body of the preview. It draws in one place, so that the height that it asks for and
// the places that it draws at are the same sums.
@interface RWPreviewView : NSView
@property(strong) RWBook *book;
- (CGFloat)heightForWidth:(CGFloat)width;
@end

@implementation RWPreviewView

- (BOOL)isFlipped {
    return YES;
}

- (BOOL)isOpaque {
    return YES;
}

- (void)viewDidChangeEffectiveAppearance {
    [super viewDidChangeEffectiveAppearance];
    self.needsDisplay = YES;
}

- (BOOL)isDark {
    NSAppearanceName match =
        [self.effectiveAppearance bestMatchFromAppearancesWithNames:@[ NSAppearanceNameAqua, NSAppearanceNameDarkAqua ]];
    return [match isEqualToString:NSAppearanceNameDarkAqua];
}

- (RynColours)colours {
    return ryn_preview_colours(self.isDark);
}

static CGFloat coverWidth(CGFloat width) {
    return width >= kWidth ? kCoverWidth : MAX(kMinCoverWidth, MIN(kCoverWidth, width * kCoverWidth / kWidth));
}

- (NSAttributedString *)titleText {
    return styled(self.book.title, font(@"LiterataDisplay-Medium", 26), 32, 0, colour(self.colours.ink));
}

- (NSAttributedString *)authorText {
    return self.book.author ? styled(self.book.author, font(@"Geist-Regular", 13.5), 20, 0, colour(self.colours.ink_2)) : nil;
}

- (NSAttributedString *)firstLinesText {
    return self.book.firstLines ? styled(self.book.firstLines, font(@"Literata-Regular", 15), 24, -1, colour(self.colours.ink_2)) : nil;
}

- (NSAttributedString *)rowText:(NSString *)value label:(BOOL)label {
    return styled(value, font(@"Geist-Regular", 12.5), 18, -1, colour(label ? self.colours.ink_2 : self.colours.ink));
}

- (CGFloat)labelColumn {
    CGFloat widest = 0;
    for (NSArray<NSString *> *row in self.book.rows) {
        widest = MAX(widest, [self rowText:row[0] label:YES].size.width);
    }
    return ryn_preview_label_column(widest);
}

// The height of the details above the rule of the first lines.
- (CGFloat)detailsHeightForWidth:(CGFloat)column {
    CGFloat height = textHeight(self.titleText, column);
    NSAttributedString *author = self.authorText;
    if (author) {
        height += textHeight(author, column);
    }
    height += kStackGap;
    CGFloat labels = self.labelColumn;
    NSUInteger index = 0;
    for (NSArray<NSString *> *row in self.book.rows) {
        height += (index++ ? kRowGap : 0) + textHeight([self rowText:row[1] label:NO], column - labels - kLabelGap);
    }
    return height;
}

- (CGFloat)heightForWidth:(CGFloat)width {
    CGFloat cover = coverWidth(width);
    CGFloat column = width - cover - 3 * kPad;
    CGFloat height = [self detailsHeightForWidth:column];
    NSAttributedString *lines = self.firstLinesText;
    if (lines) {
        height += kStackGap + 1 + kRuleGap + textHeight(lines, column);
    }
    CGFloat body = MAX(height, cover * 3 / 2) + 2 * kPad;
    return ceil(MIN(body, kMaxBodyHeight));
}

// `.cover`: a 2:3 box with a corner of 4 points and the two shadows of --sh-cover.
- (void)drawCoverShadowIn:(NSRect)box context:(CGContextRef)context {
    BOOL dark = self.isDark;
    // The shadow colour of the scheme: black in Dark, the ink of Light.
    uint32_t shade = dark ? 0x000000 : 0x0d1017;
    NSColor *ground = colour(self.colours.win);
    CGContextSaveGState(context);
    CGContextSetFillColorWithColor(context, ground.CGColor);
    // The spread of -8 of the wide shadow: the shadow of a box 8 points smaller on each side.
    NSColor *wide = [colour(shade) colorWithAlphaComponent:dark ? 0.7 : 0.30];
    CGContextSetShadowWithColor(context, CGSizeMake(0, dark ? -10 : -8), dark ? 24 : 20, wide.CGColor);
    CGContextFillRect(context, NSRectToCGRect(NSInsetRect(box, 8, 8)));
    NSColor *close = [colour(shade) colorWithAlphaComponent:dark ? 0.5 : 0.10];
    CGContextSetShadowWithColor(context, CGSizeMake(0, -1), 2, close.CGColor);
    CGContextFillRect(context, NSRectToCGRect(box));
    CGContextRestoreGState(context);
}

- (void)drawCoverIn:(NSRect)box context:(CGContextRef)context {
    [self drawCoverShadowIn:box context:context];
    NSBezierPath *corner = [NSBezierPath bezierPathWithRoundedRect:box xRadius:4 yRadius:4];
    [NSGraphicsContext saveGraphicsState];
    [corner addClip];
    CGImageRef cover = self.book.cover;
    if (cover) {
        // A cover of another shape fills the box and is cropped at its centre.
        CGFloat scale = MAX(box.size.width / CGImageGetWidth(cover), box.size.height / CGImageGetHeight(cover));
        CGFloat width = CGImageGetWidth(cover) * scale;
        CGFloat height = CGImageGetHeight(cover) * scale;
        CGRect place = CGRectMake(NSMidX(box) - width / 2, NSMidY(box) - height / 2, width, height);
        // This view is flipped, and an image draws from its own bottom edge.
        CGContextSaveGState(context);
        CGContextTranslateCTM(context, 0, CGRectGetMidY(place) * 2);
        CGContextScaleCTM(context, 1, -1);
        CGContextSetInterpolationQuality(context, kCGInterpolationHigh);
        CGContextDrawImage(context, place, cover);
        CGContextRestoreGState(context);
    } else {
        // `.cover.blank`: the title at the top, the author at the foot.
        [colour(self.colours.cover_blank) setFill];
        NSRectFill(box);
        NSRect inner = NSInsetRect(box, kCoverPad, kCoverPad);
        NSAttributedString *author = self.book.author
            ? styled(self.book.author, font(@"Geist-Regular", 11), 14, 0, colour(self.colours.ink_2))
            : nil;
        CGFloat authorHeight = author ? textHeight(author, inner.size.width) : 0;
        NSAttributedString *title = styled(self.book.title, font(@"Literata-Medium", 17), 21, 0, colour(self.colours.ink));
        NSRect titleBox = inner;
        titleBox.size.height -= authorHeight + 8;
        titleBox.size.height = floor(titleBox.size.height / 21) * 21;
        [title drawWithRect:titleBox options:kDrawing context:nil];
        if (author) {
            NSRect authorBox = NSMakeRect(inner.origin.x, NSMaxY(inner) - authorHeight, inner.size.width, authorHeight);
            [author drawWithRect:authorBox options:kDrawing context:nil];
        }
    }
    [NSGraphicsContext restoreGraphicsState];
}

- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    CGContextRef context = NSGraphicsContext.currentContext.CGContext;
    // The boards set -webkit-font-smoothing:antialiased.
    CGContextSetShouldSmoothFonts(context, false);
    [colour(self.colours.win) setFill];
    NSRectFill(self.bounds);
    if (!self.book) {
        return;
    }
    // In a wide panel the body keeps its measures and stands in the middle.
    CGFloat width = MIN(self.bounds.size.width, kWidth);
    CGFloat left = floor((self.bounds.size.width - width) / 2);
    CGFloat height = [self heightForWidth:width];
    CGFloat top = floor(MAX(0, self.bounds.size.height - height) / 2);

    CGFloat cover = coverWidth(width);
    [self drawCoverIn:NSMakeRect(left + kPad, top + kPad, cover, floor(cover * 3 / 2)) context:context];

    CGFloat x = left + kPad + cover + kPad;
    CGFloat column = width - cover - 3 * kPad;
    CGFloat y = top + kPad;
    NSAttributedString *title = self.titleText;
    CGFloat titleHeight = textHeight(title, column);
    [title drawWithRect:NSMakeRect(x, y + kTitleDrop, column, titleHeight) options:kDrawing context:nil];
    y += titleHeight;
    NSAttributedString *author = self.authorText;
    if (author) {
        CGFloat authorHeight = textHeight(author, column);
        [author drawWithRect:NSMakeRect(x, y, column, authorHeight) options:kDrawing context:nil];
        y += authorHeight;
    }
    y += kStackGap;
    CGFloat labels = self.labelColumn;
    NSUInteger index = 0;
    for (NSArray<NSString *> *row in self.book.rows) {
        y += index++ ? kRowGap : 0;
        CGFloat valueWidth = column - labels - kLabelGap;
        NSAttributedString *value = [self rowText:row[1] label:NO];
        CGFloat rowHeight = textHeight(value, valueWidth);
        [[self rowText:row[0] label:YES] drawWithRect:NSMakeRect(x, y, labels, 18) options:kDrawing context:nil];
        [value drawWithRect:NSMakeRect(x + labels + kLabelGap, y, valueWidth, rowHeight) options:kDrawing context:nil];
        y += rowHeight;
    }
    NSAttributedString *lines = self.firstLinesText;
    if (lines) {
        y += kStackGap;
        [colour(self.colours.line) setFill];
        NSRectFill(NSMakeRect(x, y, column, 1));
        y += 1 + kRuleGap;
        // Whole lines only: the last one that fits ends with an ellipsis.
        CGFloat room = MAX(24, floor((self.bounds.size.height - kPad - y) / 24) * 24);
        CGFloat linesHeight = MIN(room, textHeight(lines, column));
        [lines drawWithRect:NSMakeRect(x, y, column, linesHeight) options:kDrawing context:nil];
    }
}

// The view draws text itself, so it tells VoiceOver what it shows.
- (BOOL)isAccessibilityElement {
    return YES;
}

- (NSAccessibilityRole)accessibilityRole {
    return NSAccessibilityStaticTextRole;
}

- (NSString *)accessibilityValue {
    NSMutableArray<NSString *> *parts = [NSMutableArray arrayWithObject:self.book.title ?: @""];
    if (self.book.author) {
        [parts addObject:self.book.author];
    }
    for (NSArray<NSString *> *row in self.book.rows) {
        [parts addObject:[row componentsJoinedByString:@": "]];
    }
    if (self.book.firstLines) {
        [parts addObject:self.book.firstLines];
    }
    return [parts componentsJoinedByString:@". "];
}

@end

@interface ReadwynPreviewController : NSViewController <QLPreviewingController>
@end

@implementation ReadwynPreviewController

- (void)loadView {
    self.view = [[RWPreviewView alloc] initWithFrame:NSMakeRect(0, 0, kWidth, 400)];
}

- (void)preparePreviewOfFileAtURL:(NSURL *)url completionHandler:(void (^)(NSError *))handler {
    RWPreviewView *view = (RWPreviewView *)self.view;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
      RWBook *book = [RWBook bookAtURL:url];
      dispatch_async(dispatch_get_main_queue(), ^{
        if (!book) {
            // The system then shows its generic preview.
            handler([NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadCorruptFileError userInfo:nil]);
            return;
        }
        view.book = book;
        view.needsDisplay = YES;
        // As the board: 720 points wide, and as high as the body. In a narrower place, for
        // example a smaller panel, the cover gets smaller, and the first lines end with "…"
        // at the last line that fits.
        self.preferredContentSize = NSMakeSize(kWidth, [view heightForWidth:kWidth]);
        handler(nil);
      });
    });
}

@end
