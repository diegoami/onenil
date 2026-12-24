//! [designed: T252] The shown page's cells, written as the original's text routines write them: a character byte and an
//! attribute byte a cell, 80 cells a row, at the buffer the far pointer `DS:DD5C` names. Output only: no routine of the
//! match reads this page (the players' steps read the main page, `DS:DD58`, which is not written here). It is drawn only
//! for a player: a run with no key source writes nothing.
use super::compiled::Cpu;

/// A byte read for drawing alone: a space where the machine does not hold it.
fn byte(c: &Cpu, segment: u16, offset: u16) -> u8 {
    c.peek(segment, offset, 8).map_or(b' ', |v| v as u8)
}

fn put(c: &mut Cpu, segment: u16, offset: u16, value: u8) {
    let at = 16 * usize::from(segment) + usize::from(offset);
    if c.keys.is_some() && at < c.known.len() {
        c.e.image[at] = value;
        c.known[at] = true;
    }
}

/// The offset of the cell at the 1-based `row` and `column` of the buffer at `base`.
fn at(base: u16, row: u16, column: u16) -> u16 {
    base.wrapping_add(row.wrapping_mul(160))
        .wrapping_add(column.wrapping_mul(2))
        .wrapping_sub(162)
}

/// [confirmed: the listing `232A:0283`-`0309`, `039D`-`0418`, `24BC:0277`, `0294`, `034B`; F212] The Pascal string
/// at `text` from the cell, or ending on it where `right`: its characters, and `DS:DD64`'s low byte as each attribute.
pub(super) fn text(
    c: &mut Cpu,
    buffer: (u16, u16),
    row: u16,
    column: u16,
    text: (u16, u16),
    right: bool,
) {
    let string = pascal(c, text.1, text.0);
    characters(c, buffer, row, column, &string, right);
}

/// The Pascal string at `segment:offset`, for drawing alone.
pub(super) fn pascal(c: &Cpu, segment: u16, offset: u16) -> Vec<u8> {
    let length = u16::from(byte(c, segment, offset));
    (1..=length)
        .map(|i| byte(c, segment, offset.wrapping_add(i)))
        .collect()
}

/// [`text`] for characters already in hand.
pub(super) fn characters(
    c: &mut Cpu,
    buffer: (u16, u16),
    row: u16,
    column: u16,
    string: &[u8],
    right: bool,
) {
    let attribute = byte(c, c.r[11], 0xDD64);
    let length = string.len() as u16;
    let first = if right {
        at(buffer.0, row, column)
            .wrapping_add(2)
            .wrapping_sub(2 * length)
    } else {
        at(buffer.0, row, column)
    };
    for (i, &character) in (0u16..).zip(string) {
        put(c, buffer.1, first.wrapping_add(2 * i), character);
        put(c, buffer.1, first.wrapping_add(2 * i + 1), attribute);
    }
}

/// [confirmed: the listing `24BC:0000`-`0057`; F213 item 1] A stored screen decoded into the buffer: the 1-based start
/// cell, the rows, the cells a row, then the cells. `0xFF` sets the attribute (the next byte), `0` repeats the last cell
/// (its count follows), any other byte is a character in the attribute set.
pub(super) fn stored(c: &mut Cpu, buffer: (u16, u16), block: (u16, u16)) {
    let (mut from, segment) = block;
    let mut next = |c: &Cpu| {
        let b = byte(c, segment, from);
        from = from.wrapping_add(1);
        b
    };
    let start = u16::from(next(c)) | u16::from(next(c)) << 8;
    let mut row = buffer.0.wrapping_add(start.wrapping_sub(1).wrapping_mul(2));
    let rows = next(c);
    let width = 2 * u16::from(next(c));
    let (mut last, mut attribute) = ((0u8, 0u8), 0u8);
    for _ in 0..rows {
        let end = row.wrapping_add(width);
        let mut here = row;
        // a block is shorter than the page: a bad one stops here
        for _ in 0..2000 {
            if here == end {
                break;
            }
            match next(c) {
                0xFF => attribute = next(c),
                0 => {
                    for _ in 0..next(c) {
                        put(c, buffer.1, here, last.0);
                        put(c, buffer.1, here.wrapping_add(1), last.1);
                        here = here.wrapping_add(2);
                    }
                }
                character => {
                    last = (character, attribute);
                    put(c, buffer.1, here, character);
                    put(c, buffer.1, here.wrapping_add(1), attribute);
                    here = here.wrapping_add(2);
                }
            }
        }
        row = row.wrapping_add(160);
    }
}
