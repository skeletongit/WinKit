const ART: [&str; 16] = [
    "................",
    "..LLLLLLLLLLLL..",
    ".LLLLLLLLLLLLLL.",
    ".DKKKKKKKKKKKKD.",
    ".DKKKKKKKKKKKKD.",
    ".DKWKKKKKKKKKKD.",
    ".DKKWKKKKKKKKKD.",
    ".DKKKWKKKKKKKKD.",
    ".DKKWKKKKKKKKKD.",
    ".DKWKKKWWWWKKKD.",
    ".DKKKKKKKKKKKKD.",
    ".DKKKKKKKKKKKKD.",
    ".DKKKKKKKKKKKKD.",
    ".DKKKKKKKKKKKKD.",
    "..DDDDDDDDDDDD..",
    "................",
];

pub fn rgba(size: u32) -> Vec<u8> {
    let k = (size / 16) as usize;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size as usize {
        for x in 0..size as usize {
            px.extend_from_slice(match ART[y / k].as_bytes()[x / k] {
                b'L' => &[200, 200, 200, 255],
                b'D' => &[90, 90, 90, 255],
                b'K' => &[12, 12, 12, 255],
                b'W' => &[242, 242, 242, 255],
                _ => &[0, 0, 0, 0],
            });
        }
    }
    px
}
