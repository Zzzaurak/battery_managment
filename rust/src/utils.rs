pub fn is_whitelisted(name: &str, exe: &str, names: &[String], paths: &[String]) -> bool {
    let name_l = name.to_ascii_lowercase();
    if names.iter().any(|n| n.eq_ignore_ascii_case(&name_l) || n.eq_ignore_ascii_case(name)) {
        return true;
    }

    let exe_l = exe.to_ascii_lowercase();
    paths
        .iter()
        .any(|p| exe_l.starts_with(&p.to_ascii_lowercase()))
}

pub fn clamp_ratio(value: f32, threshold: f32) -> f32 {
    if threshold <= 0.0 {
        return 0.0;
    }
    (value / threshold).clamp(0.0, 2.0)
}
