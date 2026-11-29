use html_escape::encode_double_quoted_attribute_to_string;

// Namespaces in XML 1.0 §4: QName is either NCName or NCName ':' NCName.
pub(crate) fn is_qname(name: &str) -> bool {
    match name.split_once(':') {
        Some((prefix, local)) => is_ncname(prefix) && is_ncname(local),
        None => is_ncname(name),
    }
}

fn is_ncname(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(is_ncname_start)
        && chars.all(|ch| {
            is_ncname_start(ch)
                || matches!(ch, '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}' | '\u{203f}'..='\u{2040}')
        })
}

// XML 1.0 (Fifth Edition), production [4], excluding the namespace separator.
fn is_ncname_start(ch: char) -> bool {
    matches!(ch, 'A'..='Z' | '_' | 'a'..='z'
        | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}'
        | '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}' | '\u{200c}'..='\u{200d}'
        | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}' | '\u{3001}'..='\u{d7ff}'
        | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}' | '\u{10000}'..='\u{effff}')
}

/// The caller supplies a literal or a validated XML qualified name.
pub(crate) fn push_attribute(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    // XML parsers normalize literal tabs and line endings in attribute values to spaces.
    let mut start = 0;
    for (offset, whitespace) in value.match_indices(['\t', '\r', '\n']) {
        encode_double_quoted_attribute_to_string(&value[start..offset], out);
        out.push_str(match whitespace {
            "\t" => "&#x9;",
            "\r" => "&#xD;",
            _ => "&#xA;",
        });
        start = offset + 1;
    }
    encode_double_quoted_attribute_to_string(&value[start..], out);
    out.push('"');
}
