use super::buffer::Buffer;
use std::{collections::BTreeMap, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Source {
    Original,
    Added,
}

#[derive(Debug, PartialEq)]
pub struct Piece {
    source: Source,
    offset: usize,
    length: usize,
    // line_starts: Vec<usize>
}

pub struct PieceTable {
    // should be immutable
    original_buffer: String,
    add_buffer: String,
    // key is cumulative length up to this piece
    pieces: BTreeMap<usize, Piece>,
}

impl PieceTable {
    pub fn new(text: &str) -> Self {
        let piece = Piece {
            source: Source::Original,
            offset: 0,
            length: text.len(),
        };
        Self {
            original_buffer: text.to_string(),
            add_buffer: String::new(),
            pieces: BTreeMap::from([(0, piece)]),
        }
    }

    // Finds the piece at the given offset
    // Returns Some((key, piece, offset_within_piece))
    // or None if there are no pieces or the offset is too far
    fn find_piece_at(
        &self,
        offset: usize,
    ) -> Option<(usize, &Piece, usize)> {
        let (cum_ind, piece) = self
            .pieces
            .iter()
            .take_while(|(cum_ind, _piece)| cum_ind <= &&offset)
            .last()?;
        let offset_within_piece = offset - piece.offset;
        if offset > piece.length + piece.offset {
            return None;
        } else {
            Some((*cum_ind, piece, offset_within_piece))
        }
    }

    // fn find_pieces_in_range(
    //     &self,
    //     range: impl Into<Range<usize>>,
    // ) -> impl IntoIterator {
    //     let range = range.into();
    //     self.pieces.iter().filter_map(|(cum_ind, piece)| {
    //         if range.contains(cum_ind) || range.contains(&(*cum_ind + piece.length)) {
    //             Some(piece)
    //         } else {
    //             None
    //         }
    //     })
    // }
}

impl Buffer for PieceTable {
    fn insert(
        &mut self,
        offset: usize,
        text: &str,
    ) {
        // Add text to add_buffer
        let add_buffer_offset = self.add_buffer.len();
        self.add_buffer.push_str(text);

        // Add piece to piece table
        if let Some((cum_ind, piece, offset_within_piece)) = &self.find_piece_at(offset) {
            let left_piece = Piece {
                source: piece.source,
                offset: piece.offset,
                length: *offset_within_piece,
            };
            let new_piece = Piece {
                source: Source::Added,
                offset: add_buffer_offset,
                length: text.len(),
            };
            let right_piece = Piece {
                source: piece.source,
                offset: piece.offset + offset_within_piece,
                length: piece.length - offset_within_piece,
            };
            let new_piece_i = cum_ind + left_piece.length;
            let right_piece_i = new_piece_i + new_piece.length;
            self.pieces.insert(*cum_ind, left_piece);
            self.pieces.insert(new_piece_i, new_piece);
            self.pieces.insert(right_piece_i, right_piece);
        };
    }

    fn delete(
        &mut self,
        offset: usize,
        length: usize,
    ) {
        let range = offset..(offset + length);
        let mut size = 0;
        let affected_pieces = self.pieces.iter().filter(move |(cum_ind, piece)| {
            size = size + 1;
            range.contains(cum_ind) || range.contains(&(*cum_ind + piece.length))
        });
        let mut new_pieces = Vec::with_capacity(size);
        for (piece_start, piece) in affected_pieces {
            let left_trim = 0.max(offset - piece_start);
            let right_trim = 0.max((piece_start + piece.length) - (offset + length));
            if left_trim > 0 {
                new_pieces.push(Piece {
                    source: piece.source,
                    offset: piece.offset,
                    length: left_trim,
                });
            }
            if right_trim > 0 {
                new_pieces.push(Piece {
                    source: piece.source,
                    offset: piece.offset + piece.length - right_trim,
                    length: right_trim,
                });
            }
        }
        todo!()
    }

    fn replace(
        &mut self,
        offset: usize,
        length: usize,
        text: &str,
    ) {
        todo!()
    }

    fn char_at(
        &self,
        offset: usize,
    ) -> Option<char> {
        let (_, piece, offset_within_piece) = self.find_piece_at(offset)?;
        match piece.source {
            Source::Added => self.add_buffer.chars().nth(offset_within_piece),
            Source::Original => self.original_buffer.chars().nth(offset_within_piece),
        }
    }

    fn line_at(
        &self,
        line_number: usize,
    ) -> Option<String> {
        // self.pieces
        //     .iter()
        //     .scan(0, |line_count, (piece_start, piece)| {});
        todo!()
    }

    fn line_count(&self) -> usize {
        todo!()
    }

    fn len(&self) -> usize {
        // testtttt
        self.pieces
            .values()
            .fold(0, |acc, piece| acc + piece.length)
    }

    fn text_at(
        &self,
        start_offset: usize,
        length: usize,
    ) -> Option<String> {
        todo!()
    }

    fn full_text(&self) -> String {
        String::from_iter(self.pieces.values().map(|piece| match piece.source {
            Source::Added => {
                &self.add_buffer[piece.offset..(piece.offset + piece.length)]
            }
            Source::Original => {
                &self.original_buffer[piece.offset..(piece.offset + piece.length)]
            }
        }))
    }

    fn offset_to_line_col(
        &self,
        offset: usize,
    ) -> Option<(usize, usize)> {
        todo!()
    }

    fn line_col_to_offset(
        &self,
        line: usize,
        col: usize,
    ) -> Option<usize> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_piece_on_empty() {
        let piece_table = PieceTable::new("");
        assert_eq!(
            piece_table.find_piece_at(0).unwrap().1,
            &Piece {
                source: Source::Original,
                offset: 0,
                length: 0
            },
        );
    }

    #[test]
    fn find_piece_on_new() {
        let piece_table = PieceTable::new("Hello, World");
        assert_eq!(
            piece_table.find_piece_at(0).unwrap().1,
            &Piece {
                source: Source::Original,
                offset: 0,
                length: 12
            },
        );
    }

    #[test]
    fn insert_at_beginning() {
        let mut buffer = PieceTable::new("World");
        buffer.insert(0, "Hello, ");
        assert_eq!(buffer.full_text(), "Hello, World")
    }

    #[test]
    fn insert_at_end() {
        let mut buffer = PieceTable::new("Hello");
        buffer.insert(5, ", World");
        assert_eq!(buffer.full_text(), "Hello, World")
    }

    #[test]
    fn insert_in_middle() {
        let mut buffer = PieceTable::new("Hell World");
        buffer.insert(4, "o,");
        assert_eq!(buffer.full_text(), "Hello, World")
    }

    // #[test]
    // fn delete_from_beginning() {
    //     let mut buffer = PieceTable::new("XXXHello");
    //     buffer.delete(0, 3);
    //     assert_eq!(buffer.full_text(), "Hello")
    // }

    // #[test]
    // fn delete_from_middle() {
    //     let mut buffer = PieceTable::new("Hello, Cruel World");
    //     buffer.delete(7, 6);
    //     assert_eq!(buffer.full_text(), "Hello, World")
    // }

    // #[test]
    // fn delete_spanning_multiple_pieces() {
    //     let mut buffer = PieceTable::new("Hello, World");
    //     buffer.insert(7, "Cruel ");
    //     buffer.delete(7, 6);
    //     assert_eq!(buffer.full_text(), "Hello World")
    // }

    // #[test]
    // fn line_count_is_correct() {
    //     let buffer = PieceTable::new("line1\nline2\nline3");
    //     assert_eq!(buffer.line_count(), 3)
    // }

    #[test]
    fn length_is_correct() {
        let mut buffer = PieceTable::new("Hello, World");
        assert_eq!(buffer.len(), 12);
        buffer.insert(12, "!");
        assert_eq!(buffer.len(), 13);
    }

    // #[test]
    // fn get_line_returns_correct_content() {
    //     let buffer = PieceTable::new("alpha\nbeta\ngamma");
    //     assert_eq!(buffer.line_at(0), Some("alpha".to_string()));
    //     assert_eq!(buffer.line_at(1), Some("beta".to_string()));
    //     assert_eq!(buffer.line_at(2), Some("gamma".to_string()));
    // }

    // #[test]
    // fn offset_to_line_is_correct() {
    //     let buffer = PieceTable::new("ab\ncd\nef");
    //     assert_eq!(buffer.offset_to_line_col(0), Some((0, 0)));
    //     assert_eq!(buffer.offset_to_line_col(3), Some((1, 0)));
    //     assert_eq!(buffer.offset_to_line_col(4), Some((1, 1)));
    // }

    // #[test]
    // fn get_text_extracts_correct_range() {
    //     let buffer = PieceTable::new("Hello, World!");
    //     assert_eq!(buffer.text_at(7, 5), Some("World".to_string()));
    // }

    // #[test]
    // fn large_interleaved_inserts_and_deletes() {
    //     let mut buffer = PieceTable::new("");
    //     for _ in 0..1000 {
    //         buffer.insert(buffer.len(), "x");
    //     }
    //     for _ in 0..500 {
    //         buffer.delete(0, 1);
    //     }
    //     assert_eq!(buffer.len(), 500);
    //     assert!(buffer.full_text().chars().all(|c| c.to_string() == "x"))
    // }
}
