//! Integration test: `SiftDocument::page_words` - words with their boxes.
//!
//! The fixture is a statement-shaped page built here: a row label, then
//! figures set apart in right-aligned columns the way financial tables are
//! typeset, a figure whose thousands groups are separated by space glyphs,
//! and one word drawn invisibly the way an OCR layer is.

/// One-page PDF, 600 x 400 points, Helvetica.
fn statement_pdf() -> Vec<u8> {
    let stream = b"BT /F1 10 Tf 50 350 Td (Skatteint\xe4kter) Tj ET\n\
BT /F1 10 Tf 300 350 Td (1 234 567) Tj ET\n\
BT /F1 10 Tf 420 350 Td (\x968,8) Tj ET\n\
BT /F1 10 Tf 50 330 Td (Summa) Tj ET\n\
BT 3 Tr /F1 10 Tf 50 300 Td (ocr) Tj ET\n"
        .to_vec();
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] \
          /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
            .to_vec(),
        {
            let mut obj = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
            obj.extend_from_slice(&stream);
            obj.extend_from_slice(b"\nendstream");
            obj
        },
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ];
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
            objects.len() + 1,
            xref_offset
        )
        .as_bytes(),
    );
    pdf
}

#[test]
fn words_come_with_boxes_from_the_top_left() {
    let data = statement_pdf();
    let doc = siftx::read(&data).expect("fixture should parse");
    let page = doc
        .page_words(0)
        .expect("extraction works")
        .expect("a PDF has pages");
    assert_eq!((page.width, page.height), (600.0, 400.0));

    let texts: Vec<&str> = page.words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(
        texts,
        ["Skatteintäkter", "1", "234", "567", "–8,8", "Summa", "ocr"]
    );

    let w = |t: &str| page.words.iter().find(|w| w.text == t).unwrap();
    // the label line's baseline is 350 up, so 50 down from the top; the box
    // reaches the font size above it
    let label = w("Skatteintäkter");
    assert!((label.x0 - 50.0).abs() < 0.01, "{label:?}");
    assert!(
        (label.y1 - 50.0).abs() < 0.01 && (label.y0 - 40.0).abs() < 0.01,
        "{label:?}"
    );
    // the space-separated groups are separate words, side by side, close
    let (a, b, c) = (w("1"), w("234"), w("567"));
    assert!((a.x0 - 300.0).abs() < 0.01);
    assert!(a.x1 < b.x0 && b.x1 < c.x0, "{a:?} {b:?} {c:?}");
    assert!(b.x0 - a.x1 < 5.0, "a space's width apart: {a:?} {b:?}");
    // the next line is further down the page
    assert!(w("Summa").y0 > label.y1);
    // only the OCR word is invisible
    assert!(w("ocr").invisible);
    assert!(
        page.words
            .iter()
            .filter(|w| w.text != "ocr")
            .all(|w| !w.invisible)
    );
}

#[test]
fn a_page_past_the_end_is_an_error_and_other_formats_have_none() {
    let data = statement_pdf();
    let doc = siftx::read(&data).expect("fixture should parse");
    assert!(doc.page_words(1).is_err());

    // a 1x1 PNG
    let png: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\rIDATx\x9cc\xf8\x0f\x00\x00\x01\x01\x00\x05\x18\xd8N\x00\x00\x00\x00IEND\xaeB`\x82";
    let doc = siftx::read(png).expect("a PNG parses");
    assert_eq!(doc.page_words(0).expect("no error"), None);
}

/// One tagged page, as an office suite exports one: a heading in a bold font
/// and a paragraph, each in a marked-content sequence the structure tree
/// points at (one inline, one named in the page's /Properties), an italic
/// word inside the paragraph, and a page number drawn outside any of them.
fn tagged_pdf() -> Vec<u8> {
    let stream = b"/H1 <</MCID 0>> BDC BT /F2 18 Tf 50 350 Td (Avtal) Tj ET EMC\n\
/P /MC1 BDC BT /F1 10 Tf 50 320 Td (Hyran betalas ) Tj /F3 10 Tf (senast) Tj ET EMC\n\
BT /F1 8 Tf 290 20 Td (1) Tj ET\n"
        .to_vec();
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R /StructTreeRoot 9 0 R /MarkInfo << /Marked true >> >>"
            .to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /StructParents 0 \
          /Resources << /Font << /F1 5 0 R /F2 6 0 R /F3 7 0 R >> \
          /Properties << /MC1 8 0 R >> >> /Contents 4 0 R >>"
            .to_vec(),
        {
            let mut obj = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
            obj.extend_from_slice(&stream);
            obj.extend_from_slice(b"\nendstream");
            obj
        },
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>"
            .to_vec(),
        b"<< /MCID 1 >>".to_vec(),
        b"<< /Type /StructTreeRoot /K [ << /S /Document /Pg 3 0 R /K [ \
          << /S /H1 /K 0 >> << /S /P /K [ << /Type /MCR /MCID 1 >> ] >> ] >> ] >>"
            .to_vec(),
    ];
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
            objects.len() + 1,
            xref_offset
        )
        .as_bytes(),
    );
    pdf
}

#[test]
fn words_carry_their_size_weight_and_marked_content() {
    let data = tagged_pdf();
    let doc = siftx::read(&data).expect("fixture should parse");
    let page = doc
        .page_words(0)
        .expect("extraction works")
        .expect("a PDF has pages");
    let w = |t: &str| page.words.iter().find(|w| w.text == t).unwrap();

    let heading = w("Avtal");
    assert!((heading.size - 18.0).abs() < 0.01, "{heading:?}");
    assert!(heading.bold && !heading.italic, "{heading:?}");
    assert_eq!(heading.mcid, Some(0), "an inline property list");

    let body = w("Hyran");
    assert!(
        (body.size - 10.0).abs() < 0.01 && !body.bold && !body.italic,
        "{body:?}"
    );
    assert_eq!(body.mcid, Some(1), "a property list named in /Properties");
    let slanted = w("senast");
    assert!(slanted.italic && !slanted.bold, "{slanted:?}");
    assert_eq!(slanted.mcid, Some(1));

    assert_eq!(w("1").mcid, None, "drawn outside any marked content");
}

#[test]
fn a_tagged_page_s_structure_points_at_its_words() {
    use siftx::pdf::struct_tree::StructChild;
    let data = tagged_pdf();
    let doc = siftx::read(&data).expect("fixture should parse");
    let tree = doc.struct_tree().expect("parses").expect("tagged");
    let document = &tree.root_elements[0];
    // each element's type and its content references, as (page, mcid)
    type Refs = Vec<(Option<usize>, u32)>;
    let kinds: Vec<(String, Refs)> = document
        .children
        .iter()
        .filter_map(|c| match c {
            StructChild::Element(e) => Some(e),
            _ => None,
        })
        .map(|e| {
            let refs = e
                .children
                .iter()
                .filter_map(|c| match c {
                    StructChild::ContentRef(r) => Some((r.page, r.mcid)),
                    _ => None,
                })
                .collect();
            (e.struct_type.clone(), refs)
        })
        .collect();
    // both on page 0: the H1's bare MCID and the P's /MCR inherit the
    // Document element's /Pg
    assert_eq!(
        kinds,
        [
            ("H1".to_owned(), vec![(Some(0), 0)]),
            ("P".to_owned(), vec![(Some(0), 1)])
        ]
    );
}
