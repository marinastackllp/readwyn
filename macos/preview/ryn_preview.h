// The C entry point of crates/ryn-quicklook (src/ffi.rs). A change there changes this file.
#ifndef RYN_PREVIEW_H
#define RYN_PREVIEW_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct RynPreviewRow {
    const char *label;
    const char *value;
} RynPreviewRow;

// Every pointer stays valid until ryn_preview_free. author, cover, and first_lines can be
// NULL. All strings are UTF-8.
typedef struct RynPreview {
    const char *title;
    const char *author;
    const RynPreviewRow *rows;
    size_t row_count;
    const uint8_t *cover;
    size_t cover_len;
    const char *first_lines;
} RynPreview;

// The colours of Quire as 0xRRGGBB.
typedef struct RynColours {
    uint32_t win;
    uint32_t ink;
    uint32_t ink_2;
    uint32_t line;
    uint32_t cover_blank;
} RynColours;

// Reads the file at path. NULL if the file has no preview. The call can take as long as the
// time limit of the crate, so it never runs on the main thread.
RynPreview *ryn_preview_read(const char *path);
void ryn_preview_free(RynPreview *preview);
RynColours ryn_preview_colours(bool dark);
// The width of the column of the labels, in points, from the width of the widest label.
double ryn_preview_label_column(double widest_label);
// Sets the language of the previews from the preferred languages of the extension, the
// first first. Call it once, before the first ryn_preview_read.
void ryn_preview_set_languages(const char *const *tags, size_t count);

#endif
