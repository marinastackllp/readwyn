// Command leotaku-mobi writes an AZW3 (KF8) file from an EPUB with the Go library
// github.com/leotaku/mobi. It is the third writer of the conversion tests
// (crates/ryn-convert/tests/support/writers.rs). The library takes chapters of HTML,
// CSS flows, and decoded images; this wrapper reads the EPUB and hands them over. The
// library cannot write links between chapters or subchapters; those are the writer's
// losses.
//
// Usage: leotaku-mobi INPUT.epub OUTPUT.azw3
package main

import (
	"archive/zip"
	"bytes"
	"encoding/xml"
	"fmt"
	"hash/crc32"
	"image"
	_ "image/gif"
	_ "image/jpeg"
	_ "image/png"
	"io"
	"os"
	"path"
	"regexp"
	"strings"
	"time"

	"github.com/leotaku/mobi"
	"github.com/leotaku/mobi/records"
	"golang.org/x/text/language"
)

type container struct {
	Rootfiles []struct {
		FullPath string `xml:"full-path,attr"`
	} `xml:"rootfiles>rootfile"`
}

type item struct {
	ID         string `xml:"id,attr"`
	Href       string `xml:"href,attr"`
	MediaType  string `xml:"media-type,attr"`
	Properties string `xml:"properties,attr"`
}

type pkg struct {
	Titles    []string `xml:"metadata>title"`
	Creators  []string `xml:"metadata>creator"`
	Languages []string `xml:"metadata>language"`
	Publisher string   `xml:"metadata>publisher"`
	Metas     []struct {
		Name    string `xml:"name,attr"`
		Content string `xml:"content,attr"`
	} `xml:"metadata>meta"`
	Items []item `xml:"manifest>item"`
	Spine []struct {
		IDRef string `xml:"idref,attr"`
	} `xml:"spine>itemref"`
}

type navPoint struct {
	Label  string     `xml:"navLabel>text"`
	Src    string     `xml:"content>src,attr"`
	Points []navPoint `xml:"navPoint"`
}

type ncx struct {
	Points []navPoint `xml:"navMap>navPoint"`
}

func read(files map[string]*zip.File, name string) ([]byte, error) {
	f, ok := files[name]
	if !ok {
		return nil, fmt.Errorf("missing %s", name)
	}
	r, err := f.Open()
	if err != nil {
		return nil, err
	}
	defer r.Close()
	return io.ReadAll(r)
}

func decode(data []byte, v interface{}) error {
	d := xml.NewDecoder(bytes.NewReader(data))
	d.Strict = false
	d.Entity = xml.HTMLEntity
	return d.Decode(v)
}

// resolve joins an href to the folder of a file and drops the fragment.
func resolve(base, href string) string {
	href = strings.SplitN(href, "#", 2)[0]
	if href == "" {
		return base
	}
	return path.Clean(path.Join(path.Dir(base), href))
}

var (
	bodyRe  = regexp.MustCompile(`(?is)<body[^>]*>(.*)</body>`)
	srcRe   = regexp.MustCompile(`(?is)(<(?:img|image)\b[^>]*?\s(?:src|xlink:href)\s*=\s*)("[^"]*"|'[^']*')`)
	scriptR = regexp.MustCompile(`(?is)<script\b.*?</script>`)
)

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, "usage: leotaku-mobi INPUT.epub OUTPUT.azw3")
		os.Exit(2)
	}
	if err := run(os.Args[1], os.Args[2]); err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func run(input, output string) error {
	zr, err := zip.OpenReader(input)
	if err != nil {
		return err
	}
	defer zr.Close()
	files := map[string]*zip.File{}
	for _, f := range zr.File {
		files[f.Name] = f
	}
	raw, err := read(files, "META-INF/container.xml")
	if err != nil {
		return err
	}
	var c container
	if err := decode(raw, &c); err != nil || len(c.Rootfiles) == 0 {
		return fmt.Errorf("container: %v", err)
	}
	opfPath := c.Rootfiles[0].FullPath
	raw, err = read(files, opfPath)
	if err != nil {
		return err
	}
	var p pkg
	if err := decode(raw, &p); err != nil {
		return fmt.Errorf("package: %v", err)
	}
	byID := map[string]item{}
	for i := range p.Items {
		p.Items[i].Href = resolve(opfPath, p.Items[i].Href)
		byID[p.Items[i].ID] = p.Items[i]
	}

	// Chapter titles from the NCX: the first entry that names each file.
	titles := map[string]string{}
	for _, it := range p.Items {
		if it.MediaType != "application/x-dtbncx+xml" {
			continue
		}
		data, err := read(files, it.Href)
		if err != nil {
			continue
		}
		var n ncx
		if decode(data, &n) != nil {
			continue
		}
		var walk func([]navPoint)
		walk = func(points []navPoint) {
			for _, pt := range points {
				target := resolve(it.Href, pt.Src)
				if _, ok := titles[target]; !ok {
					titles[target] = strings.Join(strings.Fields(pt.Label), " ")
				}
				walk(pt.Points)
			}
		}
		walk(n.Points)
	}

	// The cover image: the item that <meta name="cover"> names, or the cover-image item.
	coverID := ""
	for _, m := range p.Metas {
		if m.Name == "cover" {
			coverID = m.Content
		}
	}
	for _, it := range p.Items {
		if strings.Contains(" "+it.Properties+" ", " cover-image ") {
			coverID = it.ID
		}
	}

	// Images: each decodable image item, in manifest order; the cover goes last.
	var images []image.Image
	embed := map[string]string{}
	var cover image.Image
	for _, it := range p.Items {
		if !strings.HasPrefix(it.MediaType, "image/") || it.MediaType == "image/svg+xml" {
			continue
		}
		data, err := read(files, it.Href)
		if err != nil {
			continue
		}
		img, _, err := image.Decode(bytes.NewReader(data))
		if err != nil {
			continue
		}
		if it.ID == coverID {
			cover = img
			continue
		}
		images = append(images, img)
		embed[it.Href] = fmt.Sprintf("kindle:embed:%s?mime=image/jpeg", records.To32(len(images)))
	}
	if cover != nil {
		for _, it := range p.Items {
			if it.ID == coverID {
				embed[it.Href] = fmt.Sprintf("kindle:embed:%s?mime=image/jpeg", records.To32(len(images)+1))
			}
		}
	}

	// CSS: every style sheet, as CSS flows.
	var css []string
	for _, it := range p.Items {
		if it.MediaType != "text/css" {
			continue
		}
		if data, err := read(files, it.Href); err == nil {
			css = append(css, string(data))
		}
	}

	var chapters []mobi.Chapter
	for _, ref := range p.Spine {
		it, ok := byID[ref.IDRef]
		if !ok || !strings.Contains(it.MediaType, "html") {
			continue
		}
		data, err := read(files, it.Href)
		if err != nil {
			continue
		}
		body := string(data)
		if m := bodyRe.FindStringSubmatch(body); m != nil {
			body = m[1]
		}
		body = scriptR.ReplaceAllString(body, "")
		body = srcRe.ReplaceAllStringFunc(body, func(s string) string {
			m := srcRe.FindStringSubmatch(s)
			value := m[2][1 : len(m[2])-1]
			if e, ok := embed[resolve(it.Href, value)]; ok {
				return m[1] + `"` + e + `"`
			}
			return s
		})
		title := titles[it.Href]
		if title == "" {
			title = path.Base(it.Href)
		}
		chapters = append(chapters, mobi.Chapter{Title: title, Chunks: mobi.Chunks(body)})
	}
	if len(chapters) == 0 {
		return fmt.Errorf("no chapters")
	}

	title := "Untitled"
	if len(p.Titles) > 0 {
		title = strings.TrimSpace(p.Titles[0])
	}
	lang := language.English
	if len(p.Languages) > 0 {
		if l, err := language.Parse(strings.TrimSpace(p.Languages[0])); err == nil {
			lang = l
		}
	}
	book := mobi.Book{
		Title:       title,
		Authors:     p.Creators,
		Publisher:   p.Publisher,
		CreatedDate: time.Date(2026, 10, 8, 0, 0, 0, 0, time.UTC),
		Language:    lang,
		Chapters:    chapters,
		CSSFlows:    css,
		Images:      images,
		CoverImage:  cover,
		UniqueID:    crc32.ChecksumIEEE([]byte(title)),
	}
	out, err := os.Create(output)
	if err != nil {
		return err
	}
	defer out.Close()
	return book.Realize().Write(out)
}
