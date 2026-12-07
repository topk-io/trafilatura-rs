//! Compact Markdown tables. html2markdown pads every cell to its column's widest cell and draws the
//! separator row as wide, so one long cell turns a table into hundreds of spaces and dashes per row.
//! Renderers ignore the padding; this removes it.

/// Rewrites the tables in `markdown` as `| a | b |` rows with a `| --- | --- |` separator, keeping
/// alignment colons. A table is a row followed by a separator row, and the rows after it. Rows may
/// be indented or quoted (a prefix of spaces and `>`, as in a list item or a blockquote); the prefix
/// is kept.
pub(crate) fn compact_tables(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.split('\n').collect();
    let mut out = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if i + 1 < lines.len() && is_row(lines[i]) && is_separator(lines[i + 1]) {
            out.push(compact_row(lines[i], str::to_string));
            out.push(compact_row(lines[i + 1], separator_cell));
            i += 2;
            while i < lines.len() && is_row(lines[i]) {
                out.push(compact_row(lines[i], str::to_string));
                i += 1;
            }
        } else {
            out.push(lines[i].to_string());
            i += 1;
        }
    }
    out.join("\n")
}

/// The line's indentation and blockquote markers, and the rest.
fn split_prefix(line: &str) -> (&str, &str) {
    line.split_at(line.len() - line.trim_start_matches([' ', '>']).len())
}

fn is_row(line: &str) -> bool {
    let row = split_prefix(line).1;
    row.len() >= 4 && row.starts_with("| ") && row.ends_with(" |")
}

/// The row's cells, untrimmed. Pipes inside cells are escaped (`\|`), so ` | ` only separates cells.
fn cells(line: &str) -> std::str::Split<'_, &str> {
    let row = split_prefix(line).1;
    row[2..row.len() - 2].split(" | ")
}

fn is_separator(line: &str) -> bool {
    is_row(line)
        && cells(line).all(|c| {
            let c = c.trim();
            c.contains('-') && c.chars().all(|ch| ch == '-' || ch == ':')
        })
}

fn separator_cell(cell: &str) -> String {
    match (cell.starts_with(':'), cell.ends_with(':') && cell.len() > 1) {
        (true, true) => ":-:",
        (true, false) => ":--",
        (false, true) => "--:",
        (false, false) => "---",
    }
    .to_string()
}

fn compact_row(line: &str, cell: impl Fn(&str) -> String) -> String {
    let cells: Vec<String> = cells(line).map(|c| cell(c.trim())).collect();
    format!("{}| {} |", split_prefix(line).0, cells.join(" | "))
}

#[cfg(test)]
mod tests {
    use super::compact_tables;

    #[test]
    fn removes_padding_and_long_separators() {
        let long = "x".repeat(60);
        let md = format!(
            "Intro\n\n| a{pad} | b   |\n| {dashes} | --- |\n| {long} | 1   |\n\nAfter",
            pad = " ".repeat(59),
            dashes = "-".repeat(60),
        );
        assert_eq!(
            compact_tables(&md),
            format!("Intro\n\n| a | b |\n| --- | --- |\n| {long} | 1 |\n\nAfter")
        );
    }

    #[test]
    fn keeps_alignment() {
        let md = "| left | mid  | right |\n| :--- | :--: | ----: |\n| l    |  m   |     r |";
        assert_eq!(
            compact_tables(md),
            "| left | mid | right |\n| :-- | :-: | --: |\n| l | m | r |"
        );
    }

    #[test]
    fn keeps_empty_cells_and_escaped_pipes() {
        let md = "|     | a \\| b |\n| --- | ------ |\n|     | c      |";
        assert_eq!(
            compact_tables(md),
            "|  | a \\| b |\n| --- | --- |\n|  | c |"
        );
    }

    #[test]
    fn keeps_blockquote_and_indent_prefixes() {
        let md = "> | a   | b |\n> | --- | - |\n> | x   | y |\n\n  | c |\n  | ----- |";
        assert_eq!(
            compact_tables(md),
            "> | a | b |\n> | --- | --- |\n> | x | y |\n\n  | c |\n  | --- |"
        );
    }

    #[test]
    fn leaves_other_lines_alone() {
        let md = "| not a table |\nplain text with  two spaces\n---";
        assert_eq!(compact_tables(md), md);
    }
}
