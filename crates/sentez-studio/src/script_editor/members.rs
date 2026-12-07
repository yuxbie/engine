use sentez_reflection::{MemberInfo, MemberKind, ParamInfo};

pub fn params_label(params: &[ParamInfo]) -> Vec<String> {
    params
        .iter()
        .map(|p| format!("{}: {}", p.name, p.ty.name))
        .collect()
}

/// One-line Luau-style description of a member.
pub fn describe(class: &str, m: &MemberInfo) -> String {
    match &m.kind {
        MemberKind::Property { ty, read_only, .. } => {
            format!(
                "(property) {class}.{}: {}{}",
                m.name,
                ty.name,
                if *read_only { "  [read only]" } else { "" }
            )
        }
        MemberKind::Function { params, returns } => {
            format!(
                "(method) {class}:{}({}): {}",
                m.name,
                params_label(params).join(", "),
                returns.name
            )
        }
        MemberKind::Event { params } => {
            format!(
                "(event) {class}.{}: RBXScriptSignal<{}>",
                m.name,
                params_label(params).join(", ")
            )
        }
        MemberKind::Callback { params, returns } => {
            format!(
                "(callback) {class}.{}: ({}) -> {}",
                m.name,
                params_label(params).join(", "),
                returns.name
            )
        }
    }
}

pub fn detail(m: &MemberInfo) -> String {
    match &m.kind {
        MemberKind::Property { ty, .. } => ty.name.clone(),
        MemberKind::Function { params, returns } => {
            format!("({}): {}", params_label(params).join(", "), returns.name)
        }
        MemberKind::Event { .. } => "RBXScriptSignal".into(),
        MemberKind::Callback { .. } => "callback".into(),
    }
}

/// Splits `name(a: T, b: U): R` into its parameter labels.
pub fn parse_sig_params(sig: &str) -> Vec<String> {
    let Some(open) = sig.find('(') else {
        return Vec::new();
    };
    let mut depth = 0;
    let mut cur = String::new();
    let mut out = Vec::new();
    let mut prev = ' ';
    for c in sig[open + 1..].chars() {
        let arrow = c == '>' && prev == '-';
        prev = c;
        match c {
            '>' if arrow => {}
            '(' | '{' | '<' => depth += 1,
            ')' | '}' | '>' if depth == 0 => break,
            ')' | '}' | '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_owned());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_owned());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_params_split_at_top_level_commas() {
        assert_eq!(
            parse_sig_params("find(s: string, init: number?, plain: boolean?): (number?, number?)"),
            ["s: string", "init: number?", "plain: boolean?"]
        );
        assert_eq!(parse_sig_params("clock(): number"), Vec::<String>::new());
        assert_eq!(
            parse_sig_params("f(t: {string}, f: (a, b) -> c)"),
            ["t: {string}", "f: (a, b) -> c"]
        );
    }
}
