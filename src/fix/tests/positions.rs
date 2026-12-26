use super::*;

#[test]
fn offset_supports_virtual_eof_and_unicode_boundaries() {
    assert_eq!(offset_for_position("a", 2, 1), Some(1));
    assert_eq!(offset_for_position("a\n", 2, 1), Some(2));
    assert_eq!(offset_for_position("a\n", 3, 1), Some(2));
    assert_eq!(offset_for_position("é", 1, 2), Some(0));
    assert_eq!(offset_for_position("a", 3, 1), None);
}

#[test]
fn offset_index_handles_multi_line_ranges_without_rescanning() {
    let content = "alpha\nbeta\ngamma\n";
    assert_eq!(offset_for_position(content, 1, 1), Some(0));
    assert_eq!(offset_for_position(content, 2, 1), Some(6));
    assert_eq!(offset_for_position(content, 3, 3), Some(13));
    assert_eq!(offset_for_position(content, 4, 1), Some(content.len()));
    assert_eq!(offset_for_position(content, 5, 1), Some(content.len()));
    assert_eq!(offset_for_position(content, 6, 1), None);
}
