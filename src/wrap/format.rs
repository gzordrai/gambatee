const NBSP: char = '\u{a0}';

const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

pub fn thousands(n: i64) -> String {
    let digits = n.to_string();
    let mut out = String::new();

    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(NBSP);
        }

        out.push(c);
    }

    out
}

pub fn sessions(n: i64) -> String {
    let plural = if n > 1 { "s" } else { "" };

    format!("{} session{plural}", thousands(n))
}

pub fn duration(seconds: i64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);

    if hours > 0 {
        format!("{hours}{NBSP}h{NBSP}{minutes:02}")
    } else {
        format!("{minutes}{NBSP}min")
    }
}

pub fn date(day: i32, month: i32) -> String {
    let month = usize::try_from(month - 1)
        .ok()
        .and_then(|i| MONTHS.get(i))
        .unwrap_or(&"?");

    if day == 1 {
        format!("1er {month}")
    } else {
        format!("{day} {month}")
    }
}

pub fn username_size(name: &str) -> usize {
    (50_000 / (name.chars().count().max(1) * 47)).min(62)
}
