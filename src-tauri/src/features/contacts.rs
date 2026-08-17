use crate::types::Contact;
use std::path::Path;

/// Loads contacts from .vcf (vCard) files in the configured folder.
pub fn load(folder: &str) -> Vec<Contact> {
    let path = Path::new(folder);
    if folder.is_empty() || !path.exists() {
        return vec![];
    }
    let mut contacts = vec![];
    for entry in walkdir::WalkDir::new(path)
        .max_depth(2)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.path().extension().map(|e| e == "vcf").unwrap_or(false) {
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                contacts.extend(parse_vcf(&text));
            }
        }
    }
    contacts
}

/// Minimal vCard parser: FN, EMAIL and TEL properties, multiple cards per file.
pub fn parse_vcf(text: &str) -> Vec<Contact> {
    let mut contacts = vec![];
    let mut current: Option<Contact> = None;
    for line in text.lines() {
        let line = line.trim();
        let upper = line.to_uppercase();
        if upper.starts_with("BEGIN:VCARD") {
            current = Some(Contact { name: String::new(), emails: vec![], phones: vec![] });
        } else if upper.starts_with("END:VCARD") {
            if let Some(c) = current.take() {
                if !c.name.is_empty() {
                    contacts.push(c);
                }
            }
        } else if let Some(contact) = current.as_mut() {
            // Properties may carry params: "EMAIL;TYPE=WORK:foo@bar.com"
            if let Some((prop, value)) = line.split_once(':') {
                let name = prop.split(';').next().unwrap_or("").to_uppercase();
                match name.as_str() {
                    "FN" => contact.name = value.trim().to_string(),
                    "EMAIL" => contact.emails.push(value.trim().to_string()),
                    "TEL" => contact.phones.push(value.trim().to_string()),
                    _ => {}
                }
            }
        }
    }
    contacts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_cards() {
        let vcf = "BEGIN:VCARD\nVERSION:3.0\nFN:Ada Lovelace\nEMAIL;TYPE=WORK:ada@example.com\nTEL:+1 555 0100\nEND:VCARD\nBEGIN:VCARD\nFN:Alan Turing\nEMAIL:alan@example.com\nEND:VCARD\n";
        let contacts = parse_vcf(vcf);
        assert_eq!(contacts.len(), 2);
        assert_eq!(contacts[0].name, "Ada Lovelace");
        assert_eq!(contacts[0].emails, vec!["ada@example.com"]);
        assert_eq!(contacts[0].phones, vec!["+1 555 0100"]);
        assert_eq!(contacts[1].name, "Alan Turing");
    }
}
