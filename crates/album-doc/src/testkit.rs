//! Fonts for tests: a bundled one under another name, so no other font enters the repository.

/// `font`'s bytes with family `family`, style name `style`, and the bold and italic bits set to
/// match `bits`. The glyphs stay as they are.
pub fn renamed_font(font: &[u8], family: &str, style: &str, bits: (bool, bool)) -> Vec<u8> {
    let be16 = |b: &[u8], at: usize| u16::from_be_bytes([b[at], b[at + 1]]);
    let be32 = |b: &[u8], at: usize| u32::from_be_bytes(b[at..at + 4].try_into().unwrap()) as usize;
    let count = usize::from(be16(font, 4));
    let mut tables: Vec<(Vec<u8>, Vec<u8>)> = (0..count)
        .map(|i| {
            let r = &font[12 + i * 16..28 + i * 16];
            (
                r[..4].to_vec(),
                font[be32(r, 8)..be32(r, 8) + be32(r, 12)].to_vec(),
            )
        })
        .collect();
    let (bold, italic) = bits;
    for (tag, data) in &mut tables {
        match tag.as_slice() {
            b"name" => *data = name_table(family, style),
            b"OS/2" => {
                let selection = u16::from(italic) | u16::from(bold) << 5;
                data[62..64].copy_from_slice(&selection.to_be_bytes());
            }
            b"head" => {
                let mac = u16::from(bold) | u16::from(italic) << 1;
                data[44..46].copy_from_slice(&mac.to_be_bytes());
            }
            _ => {}
        }
    }
    let mut out = font[..12].to_vec();
    let mut at = 12 + count * 16;
    for (tag, data) in &tables {
        out.extend(tag);
        out.extend(checksum(data).to_be_bytes());
        out.extend((at as u32).to_be_bytes());
        out.extend((data.len() as u32).to_be_bytes());
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

fn name_table(family: &str, style: &str) -> Vec<u8> {
    let full = format!("{family} {style}");
    let postscript: String = full.chars().filter(char::is_ascii_alphanumeric).collect();
    let names = [(1u16, family), (2, style), (4, &full), (6, &postscript)];
    let mut table = Vec::new();
    for v in [0, names.len() as u16, 6 + names.len() as u16 * 12] {
        table.extend(v.to_be_bytes());
    }
    let mut strings = Vec::new();
    for (id, text) in names {
        let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        for v in [3, 1, 0x0409, id, utf16.len() as u16, strings.len() as u16] {
            table.extend(v.to_be_bytes());
        }
        strings.extend(utf16);
    }
    table.extend(strings);
    table
}

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0, |sum, c| {
        let mut word = [0; 4];
        word[..c.len()].copy_from_slice(c);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}
