//! Integration test: a hybrid-reference file (ISO 32000-2 §7.5.8.4), the
//! kind Word's "Save as PDF" writes. The page tree is in the classic
//! cross-reference table; the structure tree lives in an object stream the
//! table lists as free and only the cross-reference stream named by the
//! trailer's /XRefStm lists. Without /XRefStm the structure root reads as
//! null and a tagged document looks untagged.

fn hybrid_pdf() -> Vec<u8> {
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut offsets = vec![0usize; 7];
    fn put(pdf: &mut Vec<u8>, offsets: &mut [usize], n: usize, body: &[u8]) {
        offsets[n] = pdf.len();
        pdf.extend_from_slice(format!("{n} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    put(
        &mut pdf,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R /StructTreeRoot 5 0 R >>",
    );
    put(
        &mut pdf,
        &mut offsets,
        2,
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    );
    put(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>",
    );
    // object 4: an object stream holding object 5, the structure root
    let inner = b"<< /Type /StructTreeRoot /K [ << /S /Document /K [] >> ] >>";
    let header = b"5 0 ";
    let mut stream = header.to_vec();
    stream.extend_from_slice(inner);
    let mut body = format!(
        "<< /Type /ObjStm /N 1 /First {} /Length {} >>\nstream\n",
        header.len(),
        stream.len()
    )
    .into_bytes();
    body.extend_from_slice(&stream);
    body.extend_from_slice(b"\nendstream");
    put(&mut pdf, &mut offsets, 4, &body);
    // object 6: the cross-reference stream for objects 4 to 6 (W 1 2 1)
    let at6 = pdf.len();
    let mut rows = Vec::new();
    rows.extend_from_slice(&[1, (offsets[4] >> 8) as u8, offsets[4] as u8, 0]);
    rows.extend_from_slice(&[2, 0, 4, 0]);
    rows.extend_from_slice(&[1, (at6 >> 8) as u8, at6 as u8, 0]);
    let mut body = format!(
        "<< /Type /XRef /Size 7 /W [1 2 1] /Index [4 3] /Length {} >>\nstream\n",
        rows.len()
    )
    .into_bytes();
    body.extend_from_slice(&rows);
    body.extend_from_slice(b"\nendstream");
    put(&mut pdf, &mut offsets, 6, &body);
    // the classic table: 4 to 6 free, as an older reader is meant to see them
    let xref = pdf.len();
    pdf.extend_from_slice(b"xref\n0 7\n0000000000 65535 f \n");
    for offset in &offsets[1..=3] {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    for _ in 4..=6 {
        pdf.extend_from_slice(b"0000000000 00001 f \n");
    }
    pdf.extend_from_slice(
        format!("trailer\n<< /Size 7 /Root 1 0 R /XRefStm {at6} >>\nstartxref\n{xref}\n%%EOF")
            .as_bytes(),
    );
    pdf
}

#[test]
fn a_hybrid_file_s_hidden_objects_are_read() {
    let data = hybrid_pdf();
    let doc = siftx::read(&data).expect("fixture should parse");
    assert_eq!(doc.page_count(), Some(1), "the classic table's objects");
    let tree = doc
        .struct_tree()
        .expect("parses")
        .expect("the structure root, from the object stream");
    assert_eq!(tree.root_elements.len(), 1);
    assert_eq!(tree.root_elements[0].struct_type, "Document");
}
