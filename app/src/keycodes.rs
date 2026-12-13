//! QMK keycodes of VIA protocol 11.
use std::{collections::HashMap, sync::LazyLock};
use zoom75::macros::{Macro, Step};

#[derive(Debug, Clone)]
pub struct Code {
    pub code: u16,
    /// What a keycap shows.
    pub cap: String,
    /// What tooltips use. Search looks in both and in `find`.
    pub name: String,
    find: String,
}

pub struct Group {
    pub title: &'static str,
    /// Whether the list shows names under the caps.
    pub named: bool,
    pub codes: Vec<Code>,
    pub note: Option<&'static str>,
}

/// Keycode, cap, name, extra search words.
type Row = (u16, &'static str, &'static str, &'static str);

/// Switches the Japanese input method. Only the app knows this code: the keyboard gets [`IME_MACRO`] and a key that plays it.
pub const IME_TOGGLE: u16 = 0xFFFF;
/// Alt+`, which Windows takes for 半角/全角 on both US and Japanese layouts.
///
/// The keyboard's own Alt+` (0x0435) lets go of Alt first, and Chrome was seen to move to its menu button, as it does for Alt alone.
/// Ctrl pressed before Alt is let go keeps a program from taking it for Alt alone.
pub const IME_MACRO: [Step; 6] =
    [Step::Down { code: 0xE2 }, Step::Down { code: 0x35 }, Step::Up { code: 0x35 }, Step::Down { code: 0xE0 }, Step::Up { code: 0xE0 }, Step::Up { code: 0xE2 }];
const MACRO: u16 = 0x7700;
pub const TRANSPARENT: u16 = 1;

#[rustfmt::skip]
const SYMBOLS: &[Row] = &[
    (0x35, "`", "バッククォート ~", ""), (0x2d, "-", "ハイフン _", ""), (0x2e, "=", "イコール +", ""), (0x2f, "[", "角かっこ {", ""), (0x30, "]", "角かっこ閉じ }", ""),
    (0x31, "\\", "バックスラッシュ |", ""), (0x33, ";", "セミコロン :", ""), (0x34, "'", "クォート \"", ""), (0x36, ",", "カンマ <", ""), (0x37, ".", "ピリオド >", ""),
    (0x38, "/", "スラッシュ ?", ""),
];
#[rustfmt::skip]
const EDITING: &[Row] = &[
    (0x29, "Esc", "エスケープ", ""), (0x2b, "Tab", "タブ", ""), (0x2c, "Space", "スペース", ""), (0x28, "Enter", "エンター", ""), (0x2a, "Back", "バックスペース Backspace", ""),
    (0x4c, "Del", "デリート Delete", ""), (0x49, "Ins", "インサート Insert", ""), (0x39, "Caps", "キャプスロック Caps Lock", ""), (0x65, "Menu", "メニュー", ""),
];
#[rustfmt::skip]
const MODIFIERS: &[Row] = &[
    (0xe0, "Ctrl", "左Ctrl", ""), (0xe1, "Shift", "左Shift", ""), (0xe2, "Alt", "左Alt", ""), (0xe3, "Win", "左Win", ""), (0xe4, "R Ctrl", "右Ctrl", ""),
    (0xe5, "R Shift", "右Shift", ""), (0xe6, "R Alt", "右Alt", ""), (0xe7, "R Win", "右Win", ""),
];
#[rustfmt::skip]
const NAVIGATION: &[Row] = &[
    (0x52, "↑", "上矢印 up", ""), (0x51, "↓", "下矢印 down", ""), (0x50, "←", "左矢印 left", ""), (0x4f, "→", "右矢印 right", ""), (0x4a, "Home", "ホーム", ""),
    (0x4d, "End", "エンド", ""), (0x4b, "PgUp", "ページアップ Page Up", ""), (0x4e, "PgDn", "ページダウン Page Down", ""),
];
#[rustfmt::skip]
const SYSTEM: &[Row] = &[
    (0x46, "PrtSc", "スクリーンショット Print Screen", ""), (0x47, "ScrLk", "スクロールロック", ""), (0x48, "Pause", "ポーズ", ""), (0xa5, "Power", "電源", ""), (0xa6, "Sleep", "スリープ", ""),
    (0xa7, "Wake", "復帰", ""),
];
#[rustfmt::skip]
const JAPANESE: &[Row] = &[
    (0x90, "IME入", "日本語入力オン", "かな lang1 ime on"), (0x91, "IME切", "日本語入力オフ", "英数 lang2 ime off"), (IME_TOGGLE, "半/全", "日本語入力の切り替え", "半角/全角 alt+` ime"),
    (0x8a, "変換", "変換", ""), (0x8b, "無変換", "無変換", ""), (0x88, "かな", "カタカナひらがな", ""), (0x87, "ろ", "ろ", ""), (0x89, "¥", "円記号", ""),
];
#[rustfmt::skip]
const MEDIA: &[Row] = &[
    (0xa8, "Mute", "消音 ミュート", ""), (0xaa, "Vol −", "音量を下げる", ""), (0xa9, "Vol +", "音量を上げる", ""), (0xae, "Play", "再生 一時停止", ""), (0xac, "Prev", "前の曲", ""),
    (0xab, "Next", "次の曲", ""), (0xad, "Stop", "停止", ""), (0xbc, "Rew", "巻き戻し", ""), (0xbb, "FFwd", "早送り", ""), (0xbd, "Bri +", "画面を明るく", ""),
    (0xbe, "Bri −", "画面を暗く", ""),
];
#[rustfmt::skip]
const APPS: &[Row] = &[
    (0xb1, "Mail", "メール", ""), (0xb2, "Calc", "電卓", ""), (0xb3, "PC", "エクスプローラー マイコンピューター", ""), (0xb4, "Find", "ブラウザー検索", ""), (0xb5, "Web", "ブラウザーホーム", ""),
    (0xb6, "Back ←", "ブラウザー 戻る", ""), (0xb7, "Fwd →", "ブラウザー 進む", ""), (0xb9, "Reload", "ブラウザー 更新", ""), (0xba, "Fav", "お気に入り", ""),
];
#[rustfmt::skip]
const NUMPAD: &[Row] = &[
    (0x53, "NumLk", "ナムロック", ""), (0x54, "Num /", "テンキー /", ""), (0x55, "Num *", "テンキー *", ""), (0x56, "Num −", "テンキー -", ""), (0x57, "Num +", "テンキー +", ""),
    (0x58, "Num ↵", "テンキー Enter", ""), (0x59, "Num 1", "テンキー 1", ""), (0x5a, "Num 2", "テンキー 2", ""), (0x5b, "Num 3", "テンキー 3", ""), (0x5c, "Num 4", "テンキー 4", ""),
    (0x5d, "Num 5", "テンキー 5", ""), (0x5e, "Num 6", "テンキー 6", ""), (0x5f, "Num 7", "テンキー 7", ""), (0x60, "Num 8", "テンキー 8", ""), (0x61, "Num 9", "テンキー 9", ""),
    (0x62, "Num 0", "テンキー 0", ""), (0x63, "Num .", "テンキー .", ""),
];
#[rustfmt::skip]
const MOUSE: &[Row] = &[
    (0xcd, "Ms ↑", "マウス 上", ""), (0xce, "Ms ↓", "マウス 下", ""), (0xcf, "Ms ←", "マウス 左", ""), (0xd0, "Ms →", "マウス 右", ""), (0xd1, "Click", "左クリック", ""),
    (0xd2, "R Click", "右クリック", ""), (0xd3, "M Click", "中クリック", ""), (0xd4, "Ms 4", "マウス 戻る", ""), (0xd5, "Ms 5", "マウス 進む", ""), (0xd9, "Wh ↑", "ホイール 上", ""),
    (0xda, "Wh ↓", "ホイール 下", ""), (0xdb, "Wh ←", "ホイール 左", ""), (0xdc, "Wh →", "ホイール 右", ""),
];
#[rustfmt::skip]
const LIGHTING: &[Row] = &[
    (0x7820, "RGB", "ライト 入切", ""), (0x7821, "RGB ▸", "次のライト効果", ""), (0x7822, "RGB ◂", "前のライト効果", ""), (0x7823, "Hue +", "色相 +", ""), (0x7824, "Hue −", "色相 −", ""),
    (0x7825, "Sat +", "彩度 +", ""), (0x7826, "Sat −", "彩度 −", ""), (0x7827, "Lum +", "ライト 明るく", ""), (0x7828, "Lum −", "ライト 暗く", ""), (0x7829, "Spd +", "ライト 速く", ""),
    (0x782a, "Spd −", "ライト 遅く", ""),
];
#[rustfmt::skip]
const DEVICE: &[Row] = &[
    (0x7f0e, "LCD", "ディスプレイ 入切", ""), (0x7f0f, "LCD ▸", "次の画面", ""), (0x7f10, "LCD ◂", "前の画面", ""), (0x7f08, "USB", "USB接続に切り替え", ""),
    (0x7f0d, "2.4G", "2.4GHz接続に切り替え", ""), (0x7f09, "BT 1", "Bluetooth 1", ""), (0x7f0a, "BT 2", "Bluetooth 2", ""), (0x7f0b, "BT 3", "Bluetooth 3", ""),
    (0x7f04, "WinMd", "Windowsモード", ""), (0x7f05, "MacMd", "Macモード", ""), (0x7f0c, "GUI", "GUIの切り替え", ""), (0x7f07, "Zzz", "キーボードをスリープ", ""),
    (0x7f06, "Lamp", "ライトのテスト", ""), (0x7f02, "Tasks", "タスクビュー", ""), (0x7f03, "Files", "エクスプローラー", ""), (0x7f00, "MCtl", "Mission Control", ""),
    (0x7f01, "LPad", "Launchpad", ""),
];

fn code(code: u16, cap: impl Into<String>, name: impl Into<String>) -> Code {
    Code { code, cap: cap.into(), name: name.into(), find: String::new() }
}

fn rows(lists: &[&[Row]]) -> Vec<Code> {
    lists.iter().flat_map(|l| l.iter()).map(|(c, cap, name, find)| Code { find: (*find).into(), ..code(*c, *cap, *name) }).collect()
}

/// Codes in a row whose caps are also their names.
fn plain<S: ToString>(first: u16, caps: impl IntoIterator<Item = S>) -> Vec<Code> {
    caps.into_iter().zip(first..).map(|(cap, c)| code(c, cap.to_string(), cap.to_string())).collect()
}

fn per_layer(first: u16, cap: &str, name: &str) -> Vec<Code> {
    (0..6).map(|n| code(first + n, format!("{cap} {n}"), format!("レイヤー{n} {name}"))).collect()
}

pub static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    let group = |title, named, codes| Group { title, named, codes, note: None };
    vec![
        group("文字", false, [plain(4, 'A'..='Z'), plain(0x1E, "1234567890".chars()), rows(&[SYMBOLS])].concat()),
        group("編集と移動", false, rows(&[EDITING, NAVIGATION, MODIFIERS, SYSTEM])),
        Group {
            note: Some("IME入、IME切、半/全は、英語配列のWindowsでも使えます。半/全は、空いているマクロを1つ使います。ほかのキーは、Windowsのキーボードの種類が日本語（106/109キー）のときだけ働きます。"),
            ..group("日本語", true, rows(&[JAPANESE]))
        },
        group("Fキー", false, [plain(0x3A, (1..=12).map(|n| format!("F{n}"))), plain(0x68, (13..=24).map(|n| format!("F{n}")))].concat()),
        group("メディア", true, rows(&[MEDIA, APPS])),
        group(
            "レイヤー",
            true,
            [per_layer(0x5220, "MO", "押している間"), per_layer(0x5260, "TG", "入切"), per_layer(0x5280, "OSL", "次の1打だけ"), per_layer(0x5200, "TO", "へ移動")].concat(),
        ),
        group("マクロ", true, (0..16).map(|n| code(MACRO + n, format!("M{}", n + 1), format!("マクロ {}", n + 1))).collect()),
        group("本体とライト", true, rows(&[DEVICE, LIGHTING])),
        group("マウス", true, rows(&[MOUSE])),
        group("テンキー", false, rows(&[NUMPAD])),
    ]
});

static OFFERED: LazyLock<Vec<Code>> = LazyLock::new(|| {
    let mut all: Vec<Code> = GROUPS.iter().flat_map(|g| g.codes.clone()).collect();
    all.push(code(TRANSPARENT, "▽", "下のレイヤーと同じ"));
    all.push(code(0, "", "何もしない"));
    all
});

static BY_CODE: LazyLock<HashMap<u16, Code>> = LazyLock::new(|| {
    // The app shows the bootloader key but never offers it.
    let boot = code(crate::core::BOOTLOADER, "Boot", "ファームウェア書き込みモード");
    OFFERED.iter().cloned().chain([boot]).map(|k| (k.code, k)).collect()
});

pub fn is_basic(code: u16) -> bool {
    (4..0xE8).contains(&code)
}

/// Every key a macro can press.
pub static BASIC: LazyLock<Vec<Code>> = LazyLock::new(|| GROUPS.iter().flat_map(|g| &g.codes).filter(|k| is_basic(k.code)).cloned().collect());

/// What a keycode read from a keyboard with these macros does: [`IME_TOGGLE`] for the key that plays [`IME_MACRO`].
pub fn from_keyboard(code: u16, macros: &[Macro]) -> u16 {
    let played = code.checked_sub(MACRO).and_then(|n| macros.get(n as usize));
    if played.is_some_and(|m| *m == IME_MACRO) { IME_TOGGLE } else { code }
}

/// The keycode to write for `code`, or `None` when no macro switches the input method yet.
pub fn to_keyboard(code: u16, macros: &[Macro]) -> Option<u16> {
    if code != IME_TOGGLE {
        return Some(code);
    }
    macros.iter().position(|m| *m == IME_MACRO).map(|n| MACRO + n as u16)
}

/// Puts [`IME_MACRO`] in the last empty macro that no key plays. False when there is none.
pub fn add_ime_macro(macros: &mut [Macro], used: impl Fn(u16) -> bool) -> bool {
    let free = (0..macros.len()).rev().find(|n| macros[*n].is_empty() && !used(MACRO + *n as u16));
    free.map(|n| macros[n] = IME_MACRO.to_vec()).is_some()
}

pub const MOD_BITS: [(u16, &str); 4] = [(1, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Win")];

fn mod_names(mask: u16) -> String {
    let right = if mask & 16 != 0 { "R " } else { "" };
    MOD_BITS.iter().filter(|(bit, _)| mask & bit != 0).map(|(_, name)| format!("{right}{name}")).collect::<Vec<_>>().join("+")
}

pub fn combo(mods: u16, key: u16) -> u16 {
    mods << 8 | key
}

pub fn mod_tap(mods: u16, key: u16) -> u16 {
    0x2000 | mods << 8 | key
}

pub fn layer_tap(layer: u16, key: u16) -> u16 {
    0x4000 | layer << 8 | key
}

/// The plain key inside a combined keycode.
pub fn inner(code: u16) -> u16 {
    if code < 0x5000 { code & 0xFF } else { 0 }
}

pub struct Label {
    pub cap: String,
    pub sub: Option<String>,
    pub name: String,
}

pub fn describe(code: u16) -> Label {
    if let Some(k) = BY_CODE.get(&code) {
        return Label { cap: k.cap.clone(), sub: None, name: k.name.clone() };
    }
    let cap = BY_CODE.get(&(code & 0xFF)).map(|k| k.cap.clone()).unwrap_or_default();
    let mask = code >> 8 & 31;
    let (sub, name) = match code {
        0x0100..0x2000 => (mod_names(mask), format!("{}+{cap}", mod_names(mask))),
        0x2000..0x4000 => (mod_names(mask), format!("短く押すと{cap}、長押しで{}", mod_names(mask))),
        0x4000..0x5000 => (format!("L{}", mask & 15), format!("短く押すと{cap}、長押しでレイヤー{}", mask & 15)),
        _ => {
            let hex = format!("0x{code:04X}");
            return Label { name: format!("アプリが知らないキーコード {hex}"), cap: hex, sub: None };
        }
    };
    Label { cap, sub: Some(sub), name }
}

/// The best matches come first.
pub fn search(query: &str) -> Vec<&'static Code> {
    let q = query.trim().to_lowercase();
    let mut found: Vec<(u8, &Code)> = OFFERED
        .iter()
        .filter_map(|k| {
            let cap = k.cap.to_lowercase();
            let rank = match () {
                _ if cap == q => 0,
                _ if cap.starts_with(&q) => 1,
                _ if format!("{cap} {} {}", k.name.to_lowercase(), k.find).contains(&q) => 2,
                _ => return None,
            };
            Some((rank, k))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, k)| k).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_keycode_is_offered_twice() {
        let mut codes: Vec<u16> = OFFERED.iter().map(|k| k.code).collect();
        let n = codes.len();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), n);
        assert!(!codes.contains(&crate::core::BOOTLOADER));
    }

    #[test]
    fn combined_codes_read_back_as_their_parts() {
        assert_eq!(describe(combo(3, 4)).name, "Ctrl+Shift+A");
        assert_eq!(describe(mod_tap(2, 0x2C)).name, "短く押すとSpace、長押しでShift");
        assert_eq!(describe(layer_tap(2, 4)).sub.as_deref(), Some("L2"));
        assert_eq!(describe(IME_TOGGLE).cap, "半/全");
        assert_eq!(describe(0x5E00).cap, "0x5E00");
        assert_eq!(inner(layer_tap(2, 4)), 4);
    }

    #[test]
    fn the_input_method_key_becomes_a_macro_and_back() {
        let mut macros = vec![Macro::new(); 16];
        macros[15] = vec![Step::Tap { code: 4 }];
        assert_eq!(to_keyboard(IME_TOGGLE, &macros), None);
        assert!(add_ime_macro(&mut macros, |code| code == 0x770E));
        assert_eq!(to_keyboard(IME_TOGGLE, &macros), Some(0x770D));
        assert_eq!(from_keyboard(0x770D, &macros), IME_TOGGLE);
        assert_eq!((from_keyboard(0x770F, &macros), from_keyboard(0x0435, &macros), to_keyboard(4, &macros)), (0x770F, 0x0435, Some(4)));
        assert!(!add_ime_macro(&mut macros, |_| true));
    }

    #[test]
    fn search_puts_the_exact_key_first() {
        assert_eq!(search("f1")[0].cap, "F1");
        assert_eq!(search("音量").len(), 2);
        assert_eq!(search("半角")[0].code, IME_TOGGLE);
    }
}
