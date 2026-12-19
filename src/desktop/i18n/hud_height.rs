//! Labs › HUD height's, Labs › Indicator follows mouse's, and Labs › Liquid
//! Glass HUD's strings in the languages whose tables live beside the main one:
//! where the dictation HUD sits and how it renders.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("HUD height", "Hauteur du HUD"),
    (
        "Choose how high the dictation HUD sits above the Dock when it's at the bottom",
        "Choisissez à quelle hauteur le HUD de dictée se place au-dessus du Dock lorsqu'il est en bas",
    ),
    ("Height", "Hauteur"),
    ("{} pt", "{} pt"),
    ("Lower", "Descendre"),
    ("Raise", "Monter"),
    ("Indicator follows mouse", "L'indicateur suit la souris"),
    (
        "Show the dictation indicator next to your mouse pointer instead of at the top or bottom of the screen",
        "Affichez l'indicateur de dictée à côté du pointeur de la souris au lieu du haut ou du bas de l'écran",
    ),
    ("Cancel dictation", "Annuler la dictée"),
    (
        "Show a Cancel button when you hover over the dictation indicator",
        "Afficher le bouton Annuler au survol de l’indicateur de dictée",
    ),
    ("Recording start cue", "Signal de début d’enregistrement"),
    (
        "When recording starts, the waveform grows and pulses blue for half a second",
        "Au début de l’enregistrement, la forme d’onde s’agrandit et pulse en bleu pendant une demi-seconde",
    ),
    ("Live text without fades", "Texte en direct sans fondu"),
    (
        "Show each word at full brightness as soon as it appears while you dictate",
        "Pendant la dictée, afficher chaque mot à pleine luminosité dès son apparition",
    ),
    ("Liquid Glass HUD", "HUD Liquid Glass"),
    (
        "Give the dictation HUD and Hex's floating panels a smoked Liquid Glass shell, and a hover button to lock or finish dictation",
        "Donnez au HUD de dictée et aux panneaux flottants de Hex une coque Liquid Glass fumée, ainsi qu'un bouton au survol pour verrouiller ou terminer la dictée",
    ),
    (
        "Lock dictation hands-free",
        "Verrouiller la dictée mains libres",
    ),
    (
        "Finish and transcribe dictation",
        "Terminer et transcrire la dictée",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("HUD height", "Altura do HUD"),
    (
        "Choose how high the dictation HUD sits above the Dock when it's at the bottom",
        "Escolha a que altura o HUD de ditado fica acima do Dock quando está embaixo",
    ),
    ("Height", "Altura"),
    ("{} pt", "{} pt"),
    ("Lower", "Baixar"),
    ("Raise", "Subir"),
    ("Indicator follows mouse", "Indicador segue o mouse"),
    (
        "Show the dictation indicator next to your mouse pointer instead of at the top or bottom of the screen",
        "Mostre o indicador de ditado ao lado do ponteiro do mouse em vez de no topo ou na parte de baixo da tela",
    ),
    ("Cancel dictation", "Cancelar ditado"),
    (
        "Show a Cancel button when you hover over the dictation indicator",
        "Mostrar o botão Cancelar ao passar o ponteiro sobre o indicador de ditado",
    ),
    ("Recording start cue", "Sinal de início da gravação"),
    (
        "When recording starts, the waveform grows and pulses blue for half a second",
        "Ao iniciar a gravação, a forma de onda aumenta e pulsa em azul por meio segundo",
    ),
    ("Live text without fades", "Texto ao vivo sem esmaecimento"),
    (
        "Show each word at full brightness as soon as it appears while you dictate",
        "Durante o ditado, mostrar cada palavra com brilho total assim que aparecer",
    ),
    ("Liquid Glass HUD", "HUD Liquid Glass"),
    (
        "Give the dictation HUD and Hex's floating panels a smoked Liquid Glass shell, and a hover button to lock or finish dictation",
        "Dê ao HUD de ditado e aos painéis flutuantes do Hex uma carcaça fumê de Liquid Glass e um botão ao passar o cursor para travar ou concluir o ditado",
    ),
    ("Lock dictation hands-free", "Travar ditado sem as mãos"),
    (
        "Finish and transcribe dictation",
        "Concluir e transcrever ditado",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("HUD height", "Высота HUD"),
    (
        "Choose how high the dictation HUD sits above the Dock when it's at the bottom",
        "Выберите, насколько высоко HUD диктовки стоит над Dock, когда он внизу",
    ),
    ("Height", "Высота"),
    ("{} pt", "{} пт"),
    ("Lower", "Ниже"),
    ("Raise", "Выше"),
    ("Indicator follows mouse", "Индикатор следует за мышью"),
    (
        "Show the dictation indicator next to your mouse pointer instead of at the top or bottom of the screen",
        "Показывать индикатор диктовки рядом с указателем мыши, а не вверху или внизу экрана",
    ),
    ("Cancel dictation", "Отменить диктовку"),
    (
        "Show a Cancel button when you hover over the dictation indicator",
        "Показывать кнопку «Отменить» при наведении указателя на индикатор диктовки",
    ),
    ("Recording start cue", "Сигнал начала записи"),
    (
        "When recording starts, the waveform grows and pulses blue for half a second",
        "В начале записи звуковая волна увеличивается и полсекунды пульсирует синим",
    ),
    (
        "Live text without fades",
        "Текст в реальном времени без затухания",
    ),
    (
        "Show each word at full brightness as soon as it appears while you dictate",
        "Во время диктовки сразу показывать каждое слово с полной яркостью",
    ),
    ("Liquid Glass HUD", "HUD Liquid Glass"),
    (
        "Give the dictation HUD and Hex's floating panels a smoked Liquid Glass shell, and a hover button to lock or finish dictation",
        "Придайте HUD диктовки и плавающим панелям Hex дымчатую оболочку Liquid Glass и кнопку при наведении для фиксации или завершения диктовки",
    ),
    (
        "Lock dictation hands-free",
        "Зафиксировать диктовку без рук",
    ),
    (
        "Finish and transcribe dictation",
        "Завершить и транскрибировать диктовку",
    ),
];

/// Hungarian, for the strings above.
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("HUD height", "Kijelző magassága"),
    (
        "Choose how high the dictation HUD sits above the Dock when it's at the bottom",
        "Válassza ki, milyen magasan legyen a diktálás kijelzője a Dock felett, amikor alul van",
    ),
    ("Height", "Magasság"),
    ("{} pt", "{} pt"),
    ("Lower", "Lejjebb"),
    ("Raise", "Feljebb"),
    ("Indicator follows mouse", "A jelző követi az egeret"),
    (
        "Show the dictation indicator next to your mouse pointer instead of at the top or bottom of the screen",
        "A diktálás jelzője az egérmutató mellett jelenjen meg a képernyő teteje vagy alja helyett",
    ),
    ("Cancel dictation", "Diktálás megszakítása"),
    (
        "Show a Cancel button when you hover over the dictation indicator",
        "A Mégse gomb megjelenítése, amikor a mutató a diktálásjelző fölé kerül",
    ),
    ("Recording start cue", "Felvétel kezdetének jelzése"),
    (
        "When recording starts, the waveform grows and pulses blue for half a second",
        "A felvétel kezdetekor a hullámforma megnő, és fél másodpercig kéken pulzál",
    ),
    ("Live text without fades", "Élő szöveg halványítás nélkül"),
    (
        "Show each word at full brightness as soon as it appears while you dictate",
        "Diktálás közben minden szó azonnal teljes fényerővel jelenik meg",
    ),
    ("Liquid Glass HUD", "Liquid Glass kijelző"),
    (
        "Give the dictation HUD and Hex's floating panels a smoked Liquid Glass shell, and a hover button to lock or finish dictation",
        "Adjon a diktálás kijelzőjének és a Hex lebegő paneljeinek füstszínű Liquid Glass burkot, valamint rámutatáskor megjelenő gombot a diktálás zárolásához vagy befejezéséhez",
    ),
    ("Lock dictation hands-free", "Kéz nélküli diktálás zárolása"),
    (
        "Finish and transcribe dictation",
        "Diktálás befejezése és leiratozása",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("HUD height", "Gösterge yüksekliği"),
    (
        "Choose how high the dictation HUD sits above the Dock when it's at the bottom",
        "Dikte göstergesi alttayken Dock'un ne kadar üstünde duracağını seçin",
    ),
    ("Height", "Yükseklik"),
    ("{} pt", "{} pt"),
    ("Lower", "Alçalt"),
    ("Raise", "Yükselt"),
    ("Indicator follows mouse", "Gösterge fareyi izler"),
    (
        "Show the dictation indicator next to your mouse pointer instead of at the top or bottom of the screen",
        "Dikte göstergesini ekranın üstü veya altı yerine fare işaretçinizin yanında gösterin",
    ),
    ("Cancel dictation", "Dikteyi iptal et"),
    (
        "Show a Cancel button when you hover over the dictation indicator",
        "İşaretçiyi dikte göstergesinin üzerine getirdiğinizde İptal düğmesini göster",
    ),
    ("Recording start cue", "Kayıt başlangıcı işareti"),
    (
        "When recording starts, the waveform grows and pulses blue for half a second",
        "Kayıt başladığında dalga biçimi büyür ve yarım saniye boyunca mavi renkte yanıp söner",
    ),
    (
        "Live text without fades",
        "Solma efekti olmadan canlı metin",
    ),
    (
        "Show each word at full brightness as soon as it appears while you dictate",
        "Dikte sırasında her sözcüğü görünür görünmez tam parlaklıkta göster",
    ),
    ("Liquid Glass HUD", "Liquid Glass gösterge"),
    (
        "Give the dictation HUD and Hex's floating panels a smoked Liquid Glass shell, and a hover button to lock or finish dictation",
        "Dikte göstergesine ve Hex'in kayan panellerine füme bir Liquid Glass kabuk, ayrıca üzerine gelindiğinde dikteyi kilitleme ya da bitirme düğmesi kazandırın",
    ),
    ("Lock dictation hands-free", "Eller serbest dikteyi kilitle"),
    (
        "Finish and transcribe dictation",
        "Dikteyi bitir ve metne dök",
    ),
];
