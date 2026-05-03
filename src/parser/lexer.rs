pub fn split_shell_words(input: &str) -> Vec<String> {
    // Final list of parsed arguments (tokens)
    let mut result = Vec::new();

    // Current token being built character by character
    let mut current = String::new();

    // Track whether we are inside quotes
    let mut in_single = false;
    let mut in_double = false;

    // Iterate over characters with lookahead capability
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            // Backslash escaping (only works outside single quotes)
            // It removes special meaning of the next character
            '\\' if !in_single => {
                if let Some(next) = chars.next() {
                    // Push next character literally (escape applied)
                    current.push(next);
                }
            }

            // Toggle single quote mode (ignored inside double quotes)
            '\'' if !in_double => in_single = !in_single, // Do NOT push quote itself → it's just a delimiter

            // Toggle double quote mode (ignored inside single quotes)
            '"' if !in_single => in_double = !in_double, // Do NOT push quote itself

            // Space acts as separator ONLY when not inside quotes
            ' ' if !in_single && !in_double => {
                if !current.is_empty() {
                    // Space acts as separator ONLY when not inside quotes
                    result.push(current.clone());
                    current.clear();
                }
                // Ignore extra spaces (they collapse)
            }
            // Normal character → just append to current token
            _ => current.push(ch),
        }
    }

    // Push last token if exists (input may not end with space)
    if !current.is_empty() {
        result.push(current);
    }

    result
}
