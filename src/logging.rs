use crate::policy::MatchedRule;

pub fn log_denial(path: &str, matched_rule: Option<&MatchedRule<'_>>) {
    let pid = unsafe { libc::getpid() };

    let rule_info = match matched_rule {
        Some(r) => format!("rule=\"{}\"(pri={})", r.pattern, r.priority),
        None => "rule=<default-deny>".to_string(),
    };

    eprintln!(
        "[SAFERM] DENIED pid={} path=\"{}\" {}",
        pid, path, rule_info
    );
}
