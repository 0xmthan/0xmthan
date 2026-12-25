const AWAKE: [&str; 8] = [
    r"              .---.         ,,",
    r"   ,,        /     \       ;,,'",
    r"  ;, ;      (  o  o )      ; ;",
    r"    ;,';,,,  \  \/ /      ,; ;",
    r" ,,,  ;,,,,;;,`   '-,;'''',,,'",
    r";,, ;,, ,,,,   ,;  ,,,'';;,,;''';",
    r"   ;,,,;    ~~'  '';,,''',,;''''",
    r"                      '''",
];
const EYES: usize = 2;
const WIDTH: usize = 38;
/// Terminal colour codes, which GitHub's logs understand too.
const PURPLE: &str = "\x1b[38;5;141m";
const RESET: &str = "\x1b[0m";

/// The octopus with `changed` listed beside it, or asleep if there is nothing.
pub fn octopus(changed: &[&str]) -> String {
    let mut art = AWAKE.map(String::from);
    let mut notes = vec![String::new()];
    if changed.is_empty() {
        art[EYES] = art[EYES].replace('o', "-");
        notes.push("nothing new, zzz".into());
    } else {
        notes.push("updated".into());
        notes.extend(changed.iter().map(|name| format!("+ {name}")));
    }

    let mut out = String::new();
    for i in 0..art.len().max(notes.len()) {
        let left = art.get(i).map_or("", String::as_str);
        let right = notes.get(i).map_or("", String::as_str);
        // Coloured line by line, as a log may not carry it over to the next.
        out += &format!("{PURPLE}{left:WIDTH$}{RESET}{right}\n");
    }
    out
}
