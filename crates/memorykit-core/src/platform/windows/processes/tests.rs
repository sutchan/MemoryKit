use super::wide_to_string;

#[test]
fn trims_utf16_names() {
    let mut buffer = [0u16; 260];
    for (index, code) in "chrome.exe".encode_utf16().enumerate() {
        buffer[index] = code;
    }
    assert_eq!(wide_to_string(&buffer), "chrome.exe");
}

#[test]
fn empty_buffer_is_empty_string() {
    let buffer = [0u16; 8];
    assert_eq!(wide_to_string(&buffer), "");
}
