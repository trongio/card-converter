//! UI text, Georgian first, then English.

use crate::Strings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ka,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ka => "ka",
            Lang::En => "en",
        }
    }

    pub fn parse(s: &str) -> Lang {
        if s.trim().eq_ignore_ascii_case("en") {
            Lang::En
        } else {
            Lang::Ka
        }
    }

    pub fn other(self) -> Lang {
        match self {
            Lang::Ka => Lang::En,
            Lang::En => Lang::Ka,
        }
    }

    pub fn t(self, key: &str) -> &'static str {
        let (_, ka, en) = TEXTS
            .iter()
            .find(|(k, _, _)| *k == key)
            .unwrap_or_else(|| panic!("missing text {key}"));
        match self {
            Lang::Ka => ka,
            Lang::En => en,
        }
    }

    pub fn strings(self) -> Strings {
        let t = |k| self.t(k).into();
        Strings {
            title: t("title"),
            subtitle: t("subtitle"),
            lang_button: t("langButton"),
            scan_hint: t("scanHint"),
            ready: t("ready"),
            copy: t("copy"),
            copied: t("copiedShort"),
            reverse_label: t("reverseLabel"),
            reverse_hint: t("reverseHint"),
            convert: t("convert"),
            history: t("history"),
            history_empty: t("historyEmpty"),
            history_empty2: t("historyEmpty2"),
            export_csv: t("exportCSV"),
            clear: t("clear"),
            click_to_copy: t("clickToCopy"),
            col_time: t("colTime"),
            col_reader: t("colReader"),
            col_controller: t("colController"),
            col_hex: t("colHex"),
            col_code_card: t("colCodeCard"),
        }
    }
}

/// key, Georgian, English
pub const TEXTS: &[(&str, &str, &str)] = &[
    ("title", "ბარათის ნომრის გადამყვანი", "Card number converter"),
    ("subtitle", "USB რიდერი → კარის კონტროლერი (Wiegand 26)", "USB reader → door controller (Wiegand 26)"),
    ("langButton", "English", "ქართული"),
    ("scanHint", "მიადეთ ბარათი რიდერს ან აკრიფეთ ნომერი და Enter", "Tap a card on the reader or type the number, then Enter"),
    ("controller", "კონტროლერის ნომერი", "Controller number"),
    ("reader", "რიდერის ნომერი", "Reader number"),
    ("hex", "HEX", "HEX"),
    ("facility", "ობიექტის კოდი", "Facility code"),
    ("card", "ბარათის ნომერი", "Card number"),
    ("copy", "კოპირება", "Copy"),
    ("copiedShort", "დაკოპირდა", "Copied"),
    ("copied", "დაკოპირდა ბუფერში: {}", "Copied to clipboard: {}"),
    ("notCopied", "ბუფერში არ დაკოპირდა: შეამოწმეთ ნომერი.", "Not copied: check the number."),
    ("clipboardFailed", "ბუფერში კოპირება ვერ მოხერხდა: {}", "Could not copy to the clipboard: {}"),
    ("waiting", "ველოდები სკანირებას", "Waiting for a scan"),
    ("reverseLabel", "საპირისპირო გადაყვანა", "Reverse lookup"),
    ("reverseHint", "კონტროლერის ნომერი ან HEX (ციფრებიანი HEX: 0x-ით)", "Controller number or hex (all-digit hex: 0x)"),
    ("convert", "გადაყვანა", "Convert"),
    ("history", "ისტორია", "History"),
    ("historyEmpty", "ჯერ არაფერი დასკანერებულა", "Nothing scanned yet"),
    ("exportCSV", "CSV ექსპორტი", "Export CSV"),
    ("clear", "გასუფთავება", "Clear"),
    ("clickToCopy", "კოპირებისთვის დააჭირეთ ნომერს", "Click a number to copy it"),
    ("saved", "შენახულია: {}", "Saved: {}"),
    ("exportFailed", "ექსპორტი ვერ მოხერხდა: {}", "Export failed: {}"),
    ("warnShort", "6-ზე ნაკლები ციფრია. რიდერი ბარათის ნომერს 5 ციფრამდე ავსებს ნულებით, ამიტომ ობიექტის კოდი ვერ დადგინდა.", "Fewer than 6 digits. The reader pads the card number to 5 digits, so the facility code could not be read."),
    ("warnFacility", "ობიექტის კოდი 255-ზე მეტია: Wiegand 26 ბარათზე ეს შეუძლებელია.", "Facility code is above 255: not possible on a Wiegand 26 card."),
    ("warnCard", "ბარათის ნომერი 65535-ზე მეტია: Wiegand 26 ბარათზე ეს შეუძლებელია.", "Card number is above 65535: not possible on a Wiegand 26 card."),
    ("errNotDigits", "რიდერის ნომერში მხოლოდ ციფრები უნდა იყოს. HEX-ისთვის გამოიყენეთ საპირისპირო ველი.", "A reader number has digits only. For hex use the reverse field."),
    ("errTooLong", "ნომერი ძალიან გრძელია.", "The number is too long."),
    ("errBadNumber", "არასწორი ნომერი: შეიყვანეთ ათობითი რიცხვი ან HEX.", "Not a valid number: enter a decimal number or hex."),
    ("errOutOfRange", "ნომერი 16777215-ზე (FFFFFF) მეტია.", "The number is above 16777215 (FFFFFF)."),
    ("ready", "მზადაა", "Ready"),
    ("preview", "Enter: შენახვა და კოპირება", "Enter: save and copy"),
    ("historyEmpty2", "ისტორია მხოლოდ ამ სესიაში ინახება", "History is kept for this session only"),
    ("colTime", "დრო", "Time"),
    ("colReader", "რიდერი", "Reader"),
    ("colController", "კონტროლერი", "Controller"),
    ("colHex", "HEX", "Hex"),
    ("colCodeCard", "კოდი / ბარათი", "Facility / card"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_complete() {
        let mut keys = std::collections::HashSet::new();
        for (k, ka, en) in TEXTS {
            assert!(keys.insert(k), "duplicate key {k}");
            for s in [ka, en] {
                assert!(!s.trim().is_empty(), "{k} is empty");
                assert!(!s.contains('\u{2014}'), "{k} contains an em dash");
            }
        }
        // every key strings() uses exists (panics otherwise)
        let _ = Lang::Ka.strings();
        let _ = Lang::En.strings();
    }
}
