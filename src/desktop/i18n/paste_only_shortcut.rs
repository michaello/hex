//! Labs › YOLO mode's paste-only shortcut row.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Paste only", ["Tylko wklej", "仅粘贴", "貼り付けのみ", "Nur einfügen", "Solo pegar", "Лише вставити"]),
    ("Paste-only shortcut", ["Skrót tylko do wklejania", "仅粘贴快捷键", "貼り付けのみのショートカット", "Nur-Einfügen-Kurzbefehl", "Atajo solo para pegar", "Скорочення лише для вставки"]),
    ("Dictates like the dictation shortcut, without pressing Return", ["Dyktuje jak skrót dyktowania, bez naciskania Return", "与听写快捷键相同，但不按回车键", "ディクテーションのショートカットと同じですが、Return は押しません", "Diktiert wie der Diktier-Kurzbefehl, drückt aber nicht die Eingabetaste", "Dicta como el atajo de dictado, sin pulsar Intro", "Диктує як скорочення диктування, але не натискає Return"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Paste only", "Coller uniquement"),
    ("Paste-only shortcut", "Raccourci coller seulement"),
    ("Dictates like the dictation shortcut, without pressing Return", "Dicte comme le raccourci de dictée, sans appuyer sur Retour"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Paste only", "Apenas colar"),
    ("Paste-only shortcut", "Atalho só para colar"),
    ("Dictates like the dictation shortcut, without pressing Return", "Dita como o atalho de ditado, sem pressionar Return"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Paste only", "Только вставить"),
    ("Paste-only shortcut", "Сочетание только для вставки"),
    ("Dictates like the dictation shortcut, without pressing Return", "Диктует как сочетание диктовки, но не нажимает Return"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Paste only", "Csak beillesztés"),
    ("Paste-only shortcut", "Csak beillesztő gyorsbillentyű"),
    ("Dictates like the dictation shortcut, without pressing Return", "Úgy diktál, mint a diktálás gyorsbillentyűje, de nem nyom Entert"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Paste only", "Yalnızca yapıştır"),
    ("Paste-only shortcut", "Yalnızca yapıştıran kısayol"),
    ("Dictates like the dictation shortcut, without pressing Return", "Dikte kısayolu gibi dikte eder, ama Return'e basmaz"),
];
