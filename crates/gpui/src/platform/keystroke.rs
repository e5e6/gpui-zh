use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fmt::{Display, Write},
};

use crate::{OperatingSystem, PlatformKeyboardMapper};

/// 这是一个辅助 trait，用于简化某些函数的实现
pub trait AsKeystroke {
    /// 返回该按键的 GPUI 表示。
    fn as_keystroke(&self) -> &Keystroke;
}

/// 由平台生成的按键及其关联元数据
#[derive(Clone, Debug, Eq, PartialEq, Default, Deserialize, Hash)]
pub struct Keystroke {
    /// 生成该按键时修饰键的状态
    pub modifiers: Modifiers,

    /// key 是所按下键帽上印制的字符
    /// 例如，对于 option-s，key 为 "s"
    /// 对于没有 ASCII 键位的键盘布局（例如泰语），
    /// 这里会给出等价的 ASCII 字符（使用 q 而不是 ๆ），
    /// 而实际输入的字符会出现在 key_char 中。
    pub key: String,

    /// key_char 是按下此绑定时可能输入的字符。
    /// 例如，对于 s 为 "s"，对于 option-s 为 "ß"，而对于 cmd-s 为 None
    pub key_char: Option<String>,
}

/// 表示一个可用于键绑定并展示给用户的按键。
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KeybindingKeystroke {
    /// The GPUI representation of the keystroke.
    inner: Keystroke,
    /// The modifiers to display.
    #[cfg(target_os = "windows")]
    display_modifiers: Modifiers,
    /// The key to display.
    #[cfg(target_os = "windows")]
    display_key: String,
}

/// `Keystroke::parse` 的错误类型。这里使用它而不是 `anyhow::Error`，
/// 是为了让 Zed 能用 markdown 显示该错误。
#[derive(Debug)]
pub struct InvalidKeystrokeError {
    /// 无效的按键。
    pub keystroke: String,
}

impl Error for InvalidKeystrokeError {}

impl Display for InvalidKeystrokeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Invalid keystroke \"{}\". {}",
            self.keystroke, KEYSTROKE_PARSE_EXPECTED_MESSAGE
        )
    }
}

/// 说明按键解析器期望何种格式的句子，以 "Expected ..." 开头
pub const KEYSTROKE_PARSE_EXPECTED_MESSAGE: &str = "Expected a sequence of modifiers \
    (`ctrl`, `alt`, `shift`, `fn`, `cmd`, `super`, or `win`) \
    followed by a key, separated by `-`.";

impl Keystroke {
    /// 匹配按键时，我们无法得知用户是想输入 key_char 还是键本身。在某些非美式键盘上，
    /// 我们绑定中使用的键位于 option 层（例如在捷克语键盘上，`$` 通过 `alt-ç` 输入），
    /// 而在某些键盘上，IME 处理程序会把一串按键转换为特定字符
    /// （例如在巴西语键盘上，`"` 通过 `" space` 输入）。
    ///
    /// 该方法假定 `self` 是用户输入的内容，而 `target` 位于键位映射中，
    /// 并针对 `target` 检查 `self` 的两种可能。
    pub fn should_match(&self, target: &KeybindingKeystroke) -> bool {
        #[cfg(not(target_os = "windows"))]
        if let Some(key_char) = self
            .key_char
            .as_ref()
            .filter(|key_char| key_char != &&self.key)
        {
            let ime_modifiers = Modifiers {
                control: self.modifiers.control,
                platform: self.modifiers.platform,
                ..Default::default()
            };

            if &target.inner.key == key_char && target.inner.modifiers == ime_modifiers {
                return true;
            }
        }

        #[cfg(target_os = "windows")]
        if let Some(key_char) = self
            .key_char
            .as_ref()
            .filter(|key_char| key_char != &&self.key)
        {
            // On Windows, if key_char is set, then the typed keystroke produced the key_char
            if &target.inner.key == key_char && target.inner.modifiers == Modifiers::none() {
                return true;
            }
        }

        target.inner.modifiers == self.modifiers && target.inner.key == self.key
    }

    /// 解析带有显式、与平台无关修饰键的静态按键。
    ///
    /// 语法：`[ctrl-][alt-][shift-][cmd-][fn-]key[->key_char]`。
    /// `key_char` 后缀用于生成测试事件。
    /// 动态输入或 `secondary-` 别名请使用 [`Self::parse_with_os`]。
    pub fn parse(source: &'static str) -> std::result::Result<Self, InvalidKeystrokeError> {
        Self::parse_internal(source, None)
    }

    /// 解析按键，并使用提供的宿主操作系统解析 `secondary-`。
    pub fn parse_with_os(
        source: &str,
        os: OperatingSystem,
    ) -> std::result::Result<Self, InvalidKeystrokeError> {
        Self::parse_internal(source, Some(os))
    }

    fn parse_internal(
        source: &str,
        os: Option<OperatingSystem>,
    ) -> std::result::Result<Self, InvalidKeystrokeError> {
        let mut modifiers = Modifiers::none();
        let mut key = None;
        let mut key_char = None;

        let mut components = source.split('-').peekable();
        while let Some(component) = components.next() {
            if component.eq_ignore_ascii_case("ctrl") {
                modifiers.control = true;
                continue;
            }
            if component.eq_ignore_ascii_case("alt") {
                modifiers.alt = true;
                continue;
            }
            if component.eq_ignore_ascii_case("shift") {
                modifiers.shift = true;
                continue;
            }
            if component.eq_ignore_ascii_case("fn") {
                modifiers.function = true;
                continue;
            }
            if component.eq_ignore_ascii_case("secondary") {
                let os = os.ok_or_else(|| InvalidKeystrokeError {
                    keystroke: source.to_owned(),
                })?;
                if os == OperatingSystem::Mac {
                    modifiers.platform = true;
                } else {
                    modifiers.control = true;
                };
                continue;
            }

            let is_platform = component.eq_ignore_ascii_case("cmd")
                || component.eq_ignore_ascii_case("super")
                || component.eq_ignore_ascii_case("win");

            if is_platform {
                modifiers.platform = true;
                continue;
            }

            let mut key_str = component.to_string();

            if let Some(next) = components.peek() {
                if next.is_empty() && source.ends_with('-') {
                    key = Some(String::from("-"));
                    break;
                } else if next.len() > 1 && next.starts_with('>') {
                    key = Some(key_str);
                    key_char = Some(String::from(&next[1..]));
                    components.next();
                } else {
                    return Err(InvalidKeystrokeError {
                        keystroke: source.to_owned(),
                    });
                }
                continue;
            }

            if component.len() == 1 && component.as_bytes()[0].is_ascii_uppercase() {
                // Convert to shift + lowercase char
                modifiers.shift = true;
                key_str.make_ascii_lowercase();
            } else {
                // convert ascii chars to lowercase so that named keys like "tab" and "enter"
                // are accepted case insensitively and stored how we expect so they are matched properly
                key_str.make_ascii_lowercase()
            }
            key = Some(key_str);
        }

        // Allow for the user to specify a keystroke modifier as the key itself
        // This sets the `key` to the modifier, and disables the modifier
        key = key.or_else(|| {
            use std::mem;
            // std::mem::take clears bool incase its true
            if mem::take(&mut modifiers.shift) {
                Some("shift".to_string())
            } else if mem::take(&mut modifiers.control) {
                Some("control".to_string())
            } else if mem::take(&mut modifiers.alt) {
                Some("alt".to_string())
            } else if mem::take(&mut modifiers.platform) {
                Some("platform".to_string())
            } else if mem::take(&mut modifiers.function) {
                Some("function".to_string())
            } else {
                None
            }
        });

        let key = key.ok_or_else(|| InvalidKeystrokeError {
            keystroke: source.to_owned(),
        })?;

        Ok(Keystroke {
            modifiers,
            key,
            key_char,
        })
    }

    /// 使用所提供宿主操作系统的修饰键拼写序列化此按键。
    pub fn unparse(&self, os: OperatingSystem) -> String {
        unparse(&self.modifiers, &self.key, os)
    }

    /// 使用所提供宿主操作系统的按键标签格式化此按键。
    pub fn display(&self, os: OperatingSystem) -> KeystrokeDisplay<'_> {
        KeystrokeDisplay {
            modifiers: &self.modifiers,
            key: &self.key,
            os,
        }
    }

    /// 如果此按键使 IME 系统处于未完成状态，
    /// 则返回 true。
    pub fn is_ime_in_progress(&self) -> bool {
        self.key_char.is_none()
            && (is_printable_key(&self.key) || self.key.is_empty())
            && !(self.modifiers.platform
                || self.modifiers.control
                || self.modifiers.function
                || self.modifiers.alt)
    }

    /// 返回一个填充了 key_char 的新按键。
    /// 这用于 dispatch_keystroke，在其中我们希望用户能够
    /// 模拟输入 "space" 等内容。
    pub fn with_simulated_ime(mut self) -> Self {
        if self.key_char.is_none()
            && !self.modifiers.platform
            && !self.modifiers.control
            && !self.modifiers.function
            && !self.modifiers.alt
        {
            self.key_char = match self.key.as_str() {
                "space" => Some(" ".into()),
                "tab" => Some("\t".into()),
                "enter" => Some("\n".into()),
                key if !is_printable_key(key) || key.is_empty() => None,
                key => {
                    if self.modifiers.shift {
                        Some(key.to_uppercase())
                    } else {
                        Some(key.into())
                    }
                }
            }
        }
        self
    }

    /// 返回键本身是否为修饰键
    pub fn is_modifier_key(&self) -> bool {
        matches!(
            self.key.as_str(),
            "shift" | "control" | "alt" | "platform" | "function"
        )
    }
}

impl KeybindingKeystroke {
    /// 使用所提供宿主操作系统的按键标签格式化此绑定。
    pub fn display(&self, os: OperatingSystem) -> KeystrokeDisplay<'_> {
        KeystrokeDisplay {
            modifiers: self.modifiers(),
            key: self.key(),
            os,
        }
    }

    #[cfg(target_os = "windows")]
    #[expect(missing_docs)]
    pub fn new(inner: Keystroke, display_modifiers: Modifiers, display_key: String) -> Self {
        KeybindingKeystroke {
            inner,
            display_modifiers,
            display_key,
        }
    }

    /// 使用给定的键盘映射器，根据给定按键创建一个新的键绑定按键。
    pub fn new_with_mapper(
        inner: Keystroke,
        use_key_equivalents: bool,
        keyboard_mapper: &dyn PlatformKeyboardMapper,
    ) -> Self {
        keyboard_mapper.map_key_equivalent(inner, use_key_equivalents)
    }

    /// 根据给定按键创建一个新的键绑定按键，不做任何平台特定的映射。
    pub fn from_keystroke(keystroke: Keystroke) -> Self {
        #[cfg(target_os = "windows")]
        {
            let key = keystroke.key.clone();
            let modifiers = keystroke.modifiers;
            KeybindingKeystroke {
                inner: keystroke,
                display_modifiers: modifiers,
                display_key: key,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            KeybindingKeystroke { inner: keystroke }
        }
    }

    /// 返回该按键的 GPUI 表示。
    pub fn inner(&self) -> &Keystroke {
        &self.inner
    }

    /// 返回修饰键。
    ///
    /// 平台相关行为：
    /// - 在 macOS 和 Linux 上，该修饰键与 `inner.modifiers` 相同，后者是按键的 GPUI 表示。
    /// - 在 Windows 上，该修饰键是显示修饰键；例如 `ctrl-@` 按键的 `inner.modifiers` 为
    /// `Modifiers::control()`，而 `display_modifiers` 为 `Modifiers::control_shift()`。
    pub fn modifiers(&self) -> &Modifiers {
        #[cfg(target_os = "windows")]
        {
            &self.display_modifiers
        }
        #[cfg(not(target_os = "windows"))]
        {
            &self.inner.modifiers
        }
    }

    /// 返回键。
    ///
    /// 平台相关行为：
    /// - 在 macOS 和 Linux 上，该键与 `inner.key` 相同，后者是按键的 GPUI 表示。
    /// - 在 Windows 上，该键是显示键；例如 `ctrl-@` 按键的 `inner.key` 为 `@`，而 `display_key` 为 `2`。
    pub fn key(&self) -> &str {
        #[cfg(target_os = "windows")]
        {
            &self.display_key
        }
        #[cfg(not(target_os = "windows"))]
        {
            &self.inner.key
        }
    }

    /// 设置修饰键。在 Windows 上，这会同时修改 `inner.modifiers` 和 `display_modifiers`。
    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.inner.modifiers = modifiers;
        #[cfg(target_os = "windows")]
        {
            self.display_modifiers = modifiers;
        }
    }

    /// 设置键。在 Windows 上，这会同时修改 `inner.key` 和 `display_key`。
    pub fn set_key(&mut self, key: String) {
        #[cfg(target_os = "windows")]
        {
            self.display_key = key.clone();
        }
        self.inner.key = key;
    }

    /// 使用所提供宿主操作系统的修饰键拼写序列化此绑定。
    pub fn unparse(&self, os: OperatingSystem) -> String {
        #[cfg(target_os = "windows")]
        {
            unparse(&self.display_modifiers, &self.display_key, os)
        }
        #[cfg(not(target_os = "windows"))]
        {
            unparse(&self.inner.modifiers, &self.inner.key, os)
        }
    }

    /// 移除 key_char
    pub fn remove_key_char(&mut self) {
        self.inner.key_char = None;
    }
}

fn is_printable_key(key: &str) -> bool {
    !matches!(
        key,
        "f1" | "f2"
            | "f3"
            | "f4"
            | "f5"
            | "f6"
            | "f7"
            | "f8"
            | "f9"
            | "f10"
            | "f11"
            | "f12"
            | "f13"
            | "f14"
            | "f15"
            | "f16"
            | "f17"
            | "f18"
            | "f19"
            | "f20"
            | "f21"
            | "f22"
            | "f23"
            | "f24"
            | "f25"
            | "f26"
            | "f27"
            | "f28"
            | "f29"
            | "f30"
            | "f31"
            | "f32"
            | "f33"
            | "f34"
            | "f35"
            | "backspace"
            | "delete"
            | "left"
            | "right"
            | "up"
            | "down"
            | "pageup"
            | "pagedown"
            | "insert"
            | "home"
            | "end"
            | "back"
            | "forward"
            | "escape"
    )
}

/// 使用显式指定的宿主操作系统格式化的按键。
pub struct KeystrokeDisplay<'a> {
    modifiers: &'a Modifiers,
    key: &'a str,
    os: OperatingSystem,
}

impl std::fmt::Display for KeystrokeDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        display_modifiers(self.modifiers, self.os, f)?;
        display_key(self.key, self.os, f)
    }
}

/// 某一时刻修饰键的状态
#[derive(Copy, Clone, Debug, Eq, PartialEq, Default, Serialize, Deserialize, Hash, JsonSchema)]
pub struct Modifiers {
    /// control 键
    #[serde(default)]
    pub control: bool,

    /// alt 键
    /// 有时也称为 'meta' 键
    #[serde(default)]
    pub alt: bool,

    /// shift 键
    #[serde(default)]
    pub shift: bool,

    /// macOS 上的 command 键
    /// Windows 上的 windows 键
    /// Linux 上的 super 键
    #[serde(default)]
    pub platform: bool,

    /// function 键
    #[serde(default)]
    pub function: bool,
}

impl Modifiers {
    /// 返回是否有任何修饰键被按下。
    pub fn modified(&self) -> bool {
        self.control || self.alt || self.shift || self.platform || self.function
    }

    /// 是否按下了语义上的“次”修饰键。
    ///
    /// 在 macOS 上，这是 command 键。
    /// 在 Linux 和 Windows 上，这是 control 键。
    pub fn secondary(&self, cx: &crate::App) -> bool {
        if cx.platform_info().is_mac() {
            self.platform
        } else {
            self.control
        }
    }

    /// 返回按下的修饰键数量。
    pub fn number_of_modifiers(&self) -> u8 {
        self.control as u8
            + self.alt as u8
            + self.shift as u8
            + self.platform as u8
            + self.function as u8
    }

    /// 返回不带任何修饰键的 [`Modifiers`]。
    pub fn none() -> Modifiers {
        Default::default()
    }

    /// 返回仅带 command 键的 [`Modifiers`]。
    pub fn command() -> Modifiers {
        Modifiers {
            platform: true,
            ..Default::default()
        }
    }

    /// 返回仅按下次修饰键的 [`Modifiers`]。
    pub fn secondary_key(cx: &crate::App) -> Modifiers {
        if cx.platform_info().is_mac() {
            Modifiers {
                platform: true,
                ..Default::default()
            }
        } else {
            Modifiers {
                control: true,
                ..Default::default()
            }
        }
    }

    /// 返回仅带 windows 键的 [`Modifiers`]。
    pub fn windows() -> Modifiers {
        Modifiers {
            platform: true,
            ..Default::default()
        }
    }

    /// 返回仅带 super 键的 [`Modifiers`]。
    pub fn super_key() -> Modifiers {
        Modifiers {
            platform: true,
            ..Default::default()
        }
    }

    /// 返回仅带 control 的 [`Modifiers`]。
    pub fn control() -> Modifiers {
        Modifiers {
            control: true,
            ..Default::default()
        }
    }

    /// 返回仅带 alt 的 [`Modifiers`]。
    pub fn alt() -> Modifiers {
        Modifiers {
            alt: true,
            ..Default::default()
        }
    }

    /// 返回仅带 shift 的 [`Modifiers`]。
    pub fn shift() -> Modifiers {
        Modifiers {
            shift: true,
            ..Default::default()
        }
    }

    /// 返回仅带 function 的 [`Modifiers`]。
    pub fn function() -> Modifiers {
        Modifiers {
            function: true,
            ..Default::default()
        }
    }

    /// 返回带 command + shift 的 [`Modifiers`]。
    pub fn command_shift() -> Modifiers {
        Modifiers {
            shift: true,
            platform: true,
            ..Default::default()
        }
    }

    /// 返回带 command + shift 的 [`Modifiers`]。
    pub fn control_shift() -> Modifiers {
        Modifiers {
            shift: true,
            control: true,
            ..Default::default()
        }
    }

    /// 检查此 [`Modifiers`] 是否为另一个 [`Modifiers`] 的子集。
    pub fn is_subset_of(&self, other: &Modifiers) -> bool {
        (*other & *self) == *self
    }
}

impl std::ops::BitOr for Modifiers {
    type Output = Self;

    fn bitor(mut self, other: Self) -> Self::Output {
        self |= other;
        self
    }
}

impl std::ops::BitOrAssign for Modifiers {
    fn bitor_assign(&mut self, other: Self) {
        self.control |= other.control;
        self.alt |= other.alt;
        self.shift |= other.shift;
        self.platform |= other.platform;
        self.function |= other.function;
    }
}

impl std::ops::BitXor for Modifiers {
    type Output = Self;
    fn bitxor(mut self, rhs: Self) -> Self::Output {
        self ^= rhs;
        self
    }
}

impl std::ops::BitXorAssign for Modifiers {
    fn bitxor_assign(&mut self, other: Self) {
        self.control ^= other.control;
        self.alt ^= other.alt;
        self.shift ^= other.shift;
        self.platform ^= other.platform;
        self.function ^= other.function;
    }
}

impl std::ops::BitAnd for Modifiers {
    type Output = Self;
    fn bitand(mut self, rhs: Self) -> Self::Output {
        self &= rhs;
        self
    }
}

impl std::ops::BitAndAssign for Modifiers {
    fn bitand_assign(&mut self, other: Self) {
        self.control &= other.control;
        self.alt &= other.alt;
        self.shift &= other.shift;
        self.platform &= other.platform;
        self.function &= other.function;
    }
}

/// 某一时刻 capslock 键的状态
#[derive(Copy, Clone, Debug, Eq, PartialEq, Default, Serialize, Deserialize, Hash, JsonSchema)]
pub struct Capslock {
    /// capslock 键处于开启状态
    #[serde(default)]
    pub on: bool,
}

impl AsKeystroke for Keystroke {
    fn as_keystroke(&self) -> &Keystroke {
        self
    }
}

impl AsKeystroke for KeybindingKeystroke {
    fn as_keystroke(&self) -> &Keystroke {
        &self.inner
    }
}

impl<T: AsKeystroke + ?Sized> AsKeystroke for &T {
    fn as_keystroke(&self) -> &Keystroke {
        (**self).as_keystroke()
    }
}

fn display_modifiers(
    modifiers: &Modifiers,
    os: OperatingSystem,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    if modifiers.control {
        f.write_str(if os == OperatingSystem::Mac {
            "^"
        } else {
            "ctrl-"
        })?;
    }
    if modifiers.alt {
        f.write_str(if os == OperatingSystem::Mac {
            "⌥"
        } else {
            "alt-"
        })?;
    }
    if modifiers.platform {
        f.write_str(match os {
            OperatingSystem::Mac => "⌘",
            OperatingSystem::Windows => "⊞",
            OperatingSystem::Linux | OperatingSystem::FreeBsd => "❖",
            OperatingSystem::Ios | OperatingSystem::Android | OperatingSystem::Unknown => "cmd-",
        })?;
    }
    if modifiers.shift {
        f.write_str(if os == OperatingSystem::Mac {
            "⇧"
        } else {
            "shift-"
        })?;
    }
    Ok(())
}

fn display_key(
    key: &str,
    os: OperatingSystem,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    let key = match key {
        "backspace" if os == OperatingSystem::Mac => '⌫',
        "up" if os == OperatingSystem::Mac => '↑',
        "down" if os == OperatingSystem::Mac => '↓',
        "left" if os == OperatingSystem::Mac => '←',
        "right" if os == OperatingSystem::Mac => '→',
        "tab" if os == OperatingSystem::Mac => '⇥',
        "escape" if os == OperatingSystem::Mac => '⎋',
        "shift" if os == OperatingSystem::Mac => '⇧',
        "control" if os == OperatingSystem::Mac => '⌃',
        "alt" if os == OperatingSystem::Mac => '⌥',
        "platform" if os == OperatingSystem::Mac => '⌘',

        key if key.len() == 1 => key.chars().next().unwrap().to_ascii_uppercase(),
        key => return f.write_str(key),
    };
    f.write_char(key)
}

#[inline]
fn unparse(modifiers: &Modifiers, key: &str, os: OperatingSystem) -> String {
    let mut result = String::new();
    if modifiers.function {
        result.push_str("fn-");
    }
    if modifiers.control {
        result.push_str("ctrl-");
    }
    if modifiers.alt {
        result.push_str("alt-");
    }
    if modifiers.platform {
        result.push_str(match os {
            OperatingSystem::Windows => "win-",
            OperatingSystem::Linux
            | OperatingSystem::FreeBsd
            | OperatingSystem::Android
            | OperatingSystem::Unknown => "super-",
            OperatingSystem::Mac | OperatingSystem::Ios => "cmd-",
        });
    }
    if modifiers.shift {
        result.push_str("shift-");
    }
    result.push_str(&key);
    result
}
