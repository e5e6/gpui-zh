use std::{
    hash::{Hash, Hasher},
    iter, mem,
    ops::Range,
};

use crate::{
    AbsoluteLength, App, Background, BackgroundTag, BorderStyle, Bounds, ContentMask, Corners,
    CornersRefinement, CursorStyle, DefiniteLength, DevicePixels, Edges, EdgesRefinement, Font,
    FontFallbacks, FontFeatures, FontStyle, FontWeight, GridLocation, Hsla, Length, Pixels, Point,
    PointRefinement, Rgba, SharedString, Size, SizeRefinement, Styled, TextRun, Window, black, phi,
    point, px, quad, rems, size,
};
use gpui_util::collections::FxHashSet;
use refineable::Refineable;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 在你自己的元素中接入 'debug_below' 样式时，请使用此结构体。如果父元素设置了此样式，则此结构体将在 GPUI 中被设置为全局值。
#[cfg(debug_assertions)]
pub struct DebugBelow;

#[cfg(debug_assertions)]
impl crate::Global for DebugBelow {}

/// 如何将图像适配到元素的边界内。
pub enum ObjectFit {
    /// 图像将被拉伸以填满元素的边界。
    Fill,
    /// 图像将被缩放以适配元素的边界内。
    Contain,
    /// 图像将被缩放以覆盖元素的边界。
    Cover,
    /// 图像将被缩小以适配元素的边界内。
    ScaleDown,
    /// 图像将保持其原始大小。
    None,
}

impl ObjectFit {
    /// 获取图像在给定边界内的边界。
    pub fn get_bounds(
        &self,
        bounds: Bounds<Pixels>,
        image_size: Size<DevicePixels>,
    ) -> Bounds<Pixels> {
        let image_size = image_size.map(|dimension| Pixels::from(u32::from(dimension)));
        let image_ratio = image_size.width / image_size.height;
        let bounds_ratio = bounds.size.width / bounds.size.height;

        match self {
            ObjectFit::Fill => bounds,
            ObjectFit::Contain => {
                let new_size = if bounds_ratio > image_ratio {
                    size(
                        image_size.width * (bounds.size.height / image_size.height),
                        bounds.size.height,
                    )
                } else {
                    size(
                        bounds.size.width,
                        image_size.height * (bounds.size.width / image_size.width),
                    )
                };

                Bounds {
                    origin: point(
                        bounds.origin.x + (bounds.size.width - new_size.width) / 2.0,
                        bounds.origin.y + (bounds.size.height - new_size.height) / 2.0,
                    ),
                    size: new_size,
                }
            }
            ObjectFit::ScaleDown => {
                // Check if the image is larger than the bounds in either dimension.
                if image_size.width > bounds.size.width || image_size.height > bounds.size.height {
                    // If the image is larger, use the same logic as Contain to scale it down.
                    let new_size = if bounds_ratio > image_ratio {
                        size(
                            image_size.width * (bounds.size.height / image_size.height),
                            bounds.size.height,
                        )
                    } else {
                        size(
                            bounds.size.width,
                            image_size.height * (bounds.size.width / image_size.width),
                        )
                    };

                    Bounds {
                        origin: point(
                            bounds.origin.x + (bounds.size.width - new_size.width) / 2.0,
                            bounds.origin.y + (bounds.size.height - new_size.height) / 2.0,
                        ),
                        size: new_size,
                    }
                } else {
                    // If the image is smaller than or equal to the container, display it at its original size,
                    // centered within the container.
                    let original_size = size(image_size.width, image_size.height);
                    Bounds {
                        origin: point(
                            bounds.origin.x + (bounds.size.width - original_size.width) / 2.0,
                            bounds.origin.y + (bounds.size.height - original_size.height) / 2.0,
                        ),
                        size: original_size,
                    }
                }
            }
            ObjectFit::Cover => {
                let new_size = if bounds_ratio > image_ratio {
                    size(
                        bounds.size.width,
                        image_size.height * (bounds.size.width / image_size.width),
                    )
                } else {
                    size(
                        image_size.width * (bounds.size.height / image_size.height),
                        bounds.size.height,
                    )
                };

                Bounds {
                    origin: point(
                        bounds.origin.x + (bounds.size.width - new_size.width) / 2.0,
                        bounds.origin.y + (bounds.size.height - new_size.height) / 2.0,
                    ),
                    size: new_size,
                }
            }
            ObjectFit::None => Bounds {
                origin: bounds.origin,
                size: image_size,
            },
        }
    }
}

/// 网格布局中列或行的最小大小。
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default, JsonSchema, Serialize, Deserialize,
)]
pub enum GridTemplateMinSize {
    /// 列或行的大小可以为 0。
    #[default]
    Zero,
    /// 列或行的大小可由最小内容决定。
    MinContent,
    /// 列或行的大小可由最大内容决定。
    MaxContent,
}

/// `grid-template-*` 值的简化表示。
#[derive(
    Copy,
    Clone,
    Refineable,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Debug,
    Default,
    JsonSchema,
    Serialize,
    Deserialize,
)]
pub struct GridTemplate {
    /// 此模板指令应重复的次数。
    pub repeat: u16,
    /// `repeat(<>, minmax(_, 1fr))` 等式中的最小大小。
    pub min_size: GridTemplateMinSize,
}

/// 可通过 `Styled` trait 应用于元素的 CSS 样式。
#[derive(Clone, Refineable, Debug)]
#[refineable(Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Style {
    /// 应使用哪种布局策略？
    pub display: Display,

    /// 是否应在屏幕上绘制该元素？
    pub visibility: Visibility,

    // Overflow properties
    /// 溢出容器的子元素应如何影响布局。
    #[refineable]
    pub overflow: Point<Overflow>,
    /// 应为 `Overflow::Scroll` 和 `Overflow::Auto` 节点的滚动条预留多少空间（以点为单位）。
    pub scrollbar_width: AbsoluteLength,
    /// x 轴和 y 轴是否应同时可滚动。
    pub allow_concurrent_scroll: bool,
    /// 是否应将滚动限制在输入手势所在的轴上。
    ///
    /// 基于像素的滚动手势会锁定到其初始主导轴。当手势方向发生较大变化时，锁定可能会解除。存在触摸阶段时会用其界定手势；对于只发出移动事件的平台，则使用超时作为后备。
    ///
    /// 这还会阻止输入被重新映射到另一个轴。例如，水平输入不会滚动仅启用了垂直溢出的容器。鼠标滚轮平台通常将普通滚轮输入报告在 Y 轴上，而将按住 Shift 的输入报告在 X 轴上。
    ///
    /// ## 动机
    ///
    /// 在 Web 上使用鼠标滚轮滚动时，上下滚动始终会滚动 Y 轴，即使鼠标位于可水平滚动的元素上也是如此。
    ///
    /// 水平滚动的唯一方法是滚动时按住 `Shift`，这会将滚动轴变为 X 轴。
    ///
    /// 目前，GPUI 的行为与 Web 不同：仅使用鼠标滚轮滚动时，它会沿 X 轴或 Y 轴滚动元素。这在滚动包含可水平滚动元素的垂直列表时会造成问题，因为当滚动到可水平滚动的元素时，滚动会被劫持。
    ///
    /// 理想情况下，我们会与 Web 的行为保持一致，从而不需要这个属性；但目前我们添加了这个需显式启用的样式属性，以限制潜在的影响范围。
    pub restrict_scroll_to_axis: bool,

    // Position properties
    /// 此结构体的 `position` 值应将什么作为基准偏移？
    pub position: Position,
    /// 应如何相对于所定义的布局微调此元素的位置？
    #[refineable]
    pub inset: Edges<Length>,

    // Size properties
    /// 设置项的初始大小。
    #[refineable]
    pub size: Size<Length>,
    /// 控制项的最小大小。
    #[refineable]
    pub min_size: Size<Length>,
    /// 控制项的最大大小。
    #[refineable]
    pub max_size: Size<Length>,
    /// 设置项的首选宽高比。该比值按宽度除以高度计算。
    pub aspect_ratio: Option<f32>,

    // Spacing Properties
    /// 每侧的外边距应有多大？
    #[refineable]
    pub margin: Edges<Length>,
    /// 每侧的内边距应有多大？
    #[refineable]
    pub padding: Edges<DefiniteLength>,
    /// 每侧的边框应有多宽？
    #[refineable]
    pub border_widths: Edges<AbsoluteLength>,

    // Alignment properties
    /// 此节点的子元素在交叉轴/块轴上如何对齐？
    pub align_items: Option<AlignItems>,
    /// 此节点在交叉轴/块轴上应如何对齐。如果未设置，则回退到父级的 [`AlignItems`]。
    pub align_self: Option<AlignSelf>,
    /// 此项内的内容在交叉轴/块轴上应如何对齐。
    pub align_content: Option<AlignContent>,
    /// 此项内的内容在主轴/行内轴上应如何对齐。
    pub justify_content: Option<JustifyContent>,
    /// 弹性容器中各项之间的间隙应有多大？
    #[refineable]
    pub gap: Size<DefiniteLength>,

    // Flexbox properties
    /// 主轴沿哪个方向延伸？
    pub flex_direction: FlexDirection,
    /// 元素应换行，还是保持在单行中？
    pub flex_wrap: FlexWrap,
    /// 设置项在主轴方向上的初始大小。
    pub flex_basis: Length,
    /// 此项在扩展以填充空间时的相对增长速率；默认值为 0.0，且该值必须为正数。
    pub flex_grow: f32,
    /// 此项在收缩以适配空间时的相对收缩速率；默认值为 1.0，且该值必须为正数。
    pub flex_shrink: f32,

    /// 此元素的填充颜色。
    pub background: Option<Fill>,

    /// 此元素的边框颜色。
    pub border_color: Option<Hsla>,

    /// 此元素的边框样式。
    pub border_style: BorderStyle,

    /// 此元素圆角的半径。
    #[refineable]
    pub corner_radii: Corners<AbsoluteLength>,

    /// 此元素的盒阴影。
    pub box_shadow: Vec<BoxShadow>,

    /// 此元素的文本样式。
    #[refineable]
    pub text: TextStyleRefinement,

    /// 鼠标指针悬停在元素上时显示的鼠标光标样式。
    pub mouse_cursor: Option<CursorStyle>,

    /// 此元素的不透明度。
    pub opacity: Option<f32>,

    /// 此元素的网格列。大致相当于 Tailwind 的 `grid-cols-<number>`。
    pub grid_cols: Option<GridTemplate>,

    /// 此元素的行跨度。相当于 Tailwind 的 `grid-rows-<number>`。
    pub grid_rows: Option<GridTemplate>,

    /// 此元素的网格位置。
    pub grid_location: Option<GridLocation>,

    /// 是否围绕此元素绘制红色调试轮廓。
    #[cfg(debug_assertions)]
    pub debug: bool,

    /// 是否围绕此元素及其所有遵循该设置的子元素绘制红色调试轮廓。
    #[cfg(debug_assertions)]
    pub debug_below: bool,
}

impl Styled for StyleRefinement {
    fn style(&mut self) -> &mut StyleRefinement {
        self
    }
}

impl StyleRefinement {
    /// 此元素的网格位置。
    pub fn grid_location_mut(&mut self) -> &mut GridLocation {
        self.grid_location.get_or_insert_default()
    }
}

/// `visibility` 属性的值，类似于 CSS 属性 `visibility`。
#[derive(Default, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum Visibility {
    /// 元素应按正常方式绘制。
    #[default]
    Visible,
    /// 元素不应被绘制，但仍应占据布局中的空间。
    Hidden,
}

/// `box-shadow` 属性的可能值。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoxShadow {
    /// 阴影应具有什么颜色？
    pub color: Hsla,
    /// 阴影应相对于其元素偏移多少？
    pub offset: Point<Pixels>,
    /// 阴影应模糊多少？
    pub blur_radius: Pixels,
    /// 阴影应扩散多少？
    pub spread_radius: Pixels,
    /// 此阴影是否为内阴影（绘制在元素边界内部）。
    pub inset: bool,
}

impl BoxShadow {
    /// 使用给定的偏移量和颜色创建一个新的 [`BoxShadow`]，参数顺序与 CSS 的 `box-shadow` 属性一致。使用构建器方法设置模糊半径、扩散半径和内阴影。
    pub fn new(offset_x: Pixels, offset_y: Pixels, color: Hsla) -> Self {
        Self {
            color,
            offset: point(offset_x, offset_y),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: false,
        }
    }

    /// 设置阴影的模糊半径。
    pub fn blur_radius(mut self, blur_radius: Pixels) -> Self {
        self.blur_radius = blur_radius;
        self
    }

    /// 设置阴影的扩散半径。
    pub fn spread_radius(mut self, spread_radius: Pixels) -> Self {
        self.spread_radius = spread_radius;
        self
    }

    /// 将阴影标记为内阴影（绘制在元素边界内部）。
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }
}

/// 如何处理文本中的空白字符。
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum WhiteSpace {
    /// 文本超出元素宽度时正常换行。
    #[default]
    Normal,
    /// 不换行，文本会超出元素宽度。
    Nowrap,
}

/// 如何截断超出元素宽度的文本。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum TextOverflow {
    /// 当文本放不下时在末尾截断，并通过显示提供的字符串来表示这种截断（例如 "very long te…"）。
    Truncate(SharedString),
    /// 当文本放不下时在开头截断，并通过在开头显示提供的字符串来表示这种截断（例如 "…ong text here"）。通常更适合文件路径，因为路径末尾比开头更重要。
    TruncateStart(SharedString),
    /// 当文本放不下时在中间截断，同时保留字符串的开头和结尾（例如 "long fi…name.rs"）。适用于文件名中前缀和扩展名都很重要的场景。
    TruncateMiddle(SharedString),
}

/// 如何在元素内对齐文本。
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum TextAlign {
    /// 将文本对齐到元素左侧。
    #[default]
    Left,

    /// 将文本在元素内居中。
    Center,

    /// 将文本对齐到元素右侧。
    Right,
}

/// 可用于在 GPUI 中设置文本样式的属性。
#[derive(Refineable, Clone, Debug, PartialEq)]
#[refineable(Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TextStyle {
    /// 文本颜色。
    pub color: Hsla,

    /// 要使用的字体族。
    pub font_family: SharedString,

    /// 要使用的字体特性。
    pub font_features: FontFeatures,

    /// 要使用的后备字体。
    pub font_fallbacks: Option<FontFallbacks>,

    /// 要使用的字体大小，单位为像素或 rem。
    pub font_size: AbsoluteLength,

    /// 要使用的行高，单位为像素或分数。
    pub line_height: DefiniteLength,

    /// 字体粗细，例如粗体。
    pub font_weight: FontWeight,

    /// 字体样式，例如斜体。
    pub font_style: FontStyle,

    /// 文本的背景颜色。
    pub background_color: Option<Hsla>,

    /// 文本的下划线样式。
    pub underline: Option<UnderlineStyle>,

    /// 文本的删除线样式。
    pub strikethrough: Option<StrikethroughStyle>,

    /// 如何处理文本中的空白字符。
    pub white_space: WhiteSpace,

    /// 如果文本超出元素宽度，则应将其截断。
    pub text_overflow: Option<TextOverflow>,

    /// 文本在元素内应如何对齐。
    pub text_align: TextAlign,

    /// 截断文本前要显示的行数。
    pub line_clamp: Option<usize>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            color: black(),
            // todo(linux) make this configurable or choose better default
            font_family: ".SystemUIFont".into(),
            font_features: FontFeatures::default(),
            font_fallbacks: None,
            font_size: rems(1.).into(),
            line_height: phi(),
            font_weight: FontWeight::default(),
            font_style: FontStyle::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
            white_space: WhiteSpace::Normal,
            text_overflow: None,
            text_align: TextAlign::default(),
            line_clamp: None,
        }
    }
}

impl TextStyle {
    /// 创建应用了给定高亮样式的新文本样式。
    pub fn highlight(mut self, style: impl Into<HighlightStyle>) -> Self {
        let style = style.into();
        if let Some(weight) = style.font_weight {
            self.font_weight = weight;
        }
        if let Some(style) = style.font_style {
            self.font_style = style;
        }

        if let Some(color) = style.color {
            self.color = self.color.blend(color);
        }

        if let Some(factor) = style.fade_out {
            self.color.fade_out(factor);
        }

        if let Some(background_color) = style.background_color {
            self.background_color = Some(background_color);
        }

        if let Some(underline) = style.underline {
            self.underline = Some(underline);
        }

        if let Some(strikethrough) = style.strikethrough {
            self.strikethrough = Some(strikethrough);
        }

        self
    }

    /// 获取此文本样式配置的字体。
    pub fn font(&self) -> Font {
        Font {
            family: self.font_family.clone(),
            features: self.font_features.clone(),
            fallbacks: self.font_fallbacks.clone(),
            weight: self.font_weight,
            style: self.font_style,
        }
    }

    /// 返回以像素为单位、四舍五入后的行高。
    pub fn line_height_in_pixels(&self, rem_size: Pixels) -> Pixels {
        self.line_height.to_pixels(self.font_size, rem_size).round()
    }

    /// 针对给定文本长度，将此文本样式转换为 [`TextRun`]。
    pub fn to_run(&self, len: usize) -> TextRun {
        TextRun {
            len,
            font: Font {
                family: self.font_family.clone(),
                features: self.font_features.clone(),
                fallbacks: self.font_fallbacks.clone(),
                weight: self.font_weight,
                style: self.font_style,
            },
            color: self.color,
            background_color: self.background_color,
            underline: self.underline,
            strikethrough: self.strikethrough,
        }
    }
}

/// 要应用的高亮样式，与 `TextStyle` 类似，但用于单一字体、字号和间距统一的文本。
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HighlightStyle {
    /// 文本颜色。
    pub color: Option<Hsla>,

    /// 字体粗细，例如粗体。
    pub font_weight: Option<FontWeight>,

    /// 字体样式，例如斜体。
    pub font_style: Option<FontStyle>,

    /// 文本的背景颜色。
    pub background_color: Option<Hsla>,

    /// 文本的下划线样式。
    pub underline: Option<UnderlineStyle>,

    /// 文本的下划线样式。
    pub strikethrough: Option<StrikethroughStyle>,

    /// 类似于 CSS 的 `opacity` 属性，这会使文本颜色变得不那么鲜艳。
    pub fade_out: Option<f32>,
}

impl Eq for HighlightStyle {}

impl Hash for HighlightStyle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.color.hash(state);
        self.font_weight.hash(state);
        self.font_style.hash(state);
        self.background_color.hash(state);
        self.underline.hash(state);
        self.strikethrough.hash(state);
        state.write_u32(u32::from_be_bytes(
            self.fade_out.map(|f| f.to_be_bytes()).unwrap_or_default(),
        ));
    }
}

impl Style {
    /// 如果样式可见且背景不透明，则返回 true。
    pub fn has_opaque_background(&self) -> bool {
        self.background
            .as_ref()
            .is_some_and(|fill| fill.color().is_some_and(|color| !color.is_transparent()))
    }

    /// 获取此元素样式中的文本样式。
    pub fn text_style(&self) -> Option<&TextStyleRefinement> {
        if self.text.is_some() {
            Some(&self.text)
        } else {
            None
        }
    }

    /// 根据给定边界获取此元素样式的内容遮罩。如果元素没有隐藏其溢出内容，则返回 `None`。
    pub fn overflow_mask(
        &self,
        bounds: Bounds<Pixels>,
        rem_size: Pixels,
    ) -> Option<ContentMask<Pixels>> {
        match self.overflow {
            Point {
                x: Overflow::Visible,
                y: Overflow::Visible,
            } => None,
            _ => {
                let mut min = bounds.origin;
                let mut max = bounds.bottom_right();

                if self
                    .border_color
                    .is_some_and(|color| !color.is_transparent())
                {
                    min.x += self.border_widths.left.to_pixels(rem_size);
                    max.x -= self.border_widths.right.to_pixels(rem_size);
                    min.y += self.border_widths.top.to_pixels(rem_size);
                    max.y -= self.border_widths.bottom.to_pixels(rem_size);
                }

                let bounds = match (
                    self.overflow.x == Overflow::Visible,
                    self.overflow.y == Overflow::Visible,
                ) {
                    // x and y both visible
                    (true, true) => return None,
                    // x visible, y hidden
                    (true, false) => Bounds::from_corners(
                        point(min.x, bounds.origin.y),
                        point(max.x, bounds.bottom_right().y),
                    ),
                    // x hidden, y visible
                    (false, true) => Bounds::from_corners(
                        point(bounds.origin.x, min.y),
                        point(bounds.bottom_right().x, max.y),
                    ),
                    // both hidden
                    (false, false) => Bounds::from_corners(min, max),
                };

                Some(ContentMask { bounds })
            }
        }
    }

    /// 绘制应用了此样式的元素的背景。
    pub fn paint(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
        continuation: impl FnOnce(&mut Window, &mut App),
    ) {
        #[cfg(debug_assertions)]
        if self.debug_below {
            cx.set_global(DebugBelow)
        }

        #[cfg(debug_assertions)]
        if self.debug || cx.has_global::<DebugBelow>() {
            window.paint_quad(crate::outline(bounds, crate::red(), BorderStyle::default()));
        }

        let rem_size = window.rem_size();
        let corner_radii = self
            .corner_radii
            .to_pixels(rem_size)
            .clamp_radii_for_quad_size(bounds.size);

        window.paint_drop_shadows(bounds, corner_radii, &self.box_shadow);

        let background_color = self.background.as_ref().and_then(Fill::color);
        if background_color.is_some_and(|color| !color.is_transparent()) {
            let mut border_color = match background_color {
                Some(color) => match color.tag {
                    BackgroundTag::Solid
                    | BackgroundTag::PatternSlash
                    | BackgroundTag::Checkerboard => color.solid,

                    BackgroundTag::LinearGradient => color
                        .colors
                        .first()
                        .map(|stop| stop.color)
                        .unwrap_or_default(),
                },
                None => Hsla::default(),
            };
            border_color.a = 0.;
            window.paint_quad(quad(
                bounds,
                corner_radii,
                background_color.unwrap_or_default(),
                Edges::default(),
                border_color,
                self.border_style,
            ));
        }

        window.paint_inset_shadows(bounds, corner_radii, &self.box_shadow);

        continuation(window, cx);

        if self.is_border_visible() {
            let border_widths = self.border_widths.to_pixels(rem_size);
            let mut background = self.border_color.unwrap_or_default();
            background.a = 0.;
            window.paint_quad(quad(
                bounds,
                corner_radii,
                background,
                border_widths,
                self.border_color.unwrap_or_default(),
                self.border_style,
            ));
        }

        #[cfg(debug_assertions)]
        if self.debug_below {
            cx.remove_global::<DebugBelow>();
        }
    }

    fn is_border_visible(&self) -> bool {
        self.border_color
            .is_some_and(|color| !color.is_transparent())
            && self.border_widths.any(|length| !length.is_zero())
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            display: Display::Block,
            visibility: Visibility::Visible,
            overflow: Point {
                x: Overflow::Visible,
                y: Overflow::Visible,
            },
            allow_concurrent_scroll: false,
            restrict_scroll_to_axis: false,
            scrollbar_width: AbsoluteLength::default(),
            position: Position::Relative,
            inset: Edges::auto(),
            margin: Edges::<Length>::zero(),
            padding: Edges::<DefiniteLength>::zero(),
            border_widths: Edges::<AbsoluteLength>::zero(),
            size: Size::auto(),
            min_size: Size::auto(),
            max_size: Size::auto(),
            aspect_ratio: None,
            gap: Size::default(),
            // Alignment
            align_items: None,
            align_self: None,
            align_content: None,
            justify_content: None,
            // Flexbox
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::NoWrap,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Length::Auto,
            background: None,
            border_color: None,
            border_style: BorderStyle::default(),
            corner_radii: Corners::default(),
            box_shadow: Default::default(),
            text: TextStyleRefinement::default(),
            mouse_cursor: None,
            opacity: None,
            grid_rows: None,
            grid_cols: None,
            grid_location: None,

            #[cfg(debug_assertions)]
            debug: false,
            #[cfg(debug_assertions)]
            debug_below: false,
        }
    }
}

/// 可应用于下划线的属性。
#[derive(
    Refineable, Copy, Clone, Default, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct UnderlineStyle {
    /// 下划线的粗细。
    pub thickness: Pixels,

    /// 下划线的颜色。
    pub color: Option<Hsla>,

    /// 下划线是否应为波浪形，例如拼写检查器中的样式。
    pub wavy: bool,
}

/// 可应用于删除线的属性。
#[derive(
    Refineable, Copy, Clone, Default, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct StrikethroughStyle {
    /// 删除线的粗细。
    pub thickness: Pixels,

    /// 删除线的颜色。
    pub color: Option<Hsla>,
}

/// 可应用于形状的填充类型。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum Fill {
    /// 纯色填充。
    Color(Background),
}

impl Fill {
    /// 如果此填充是纯色，则将其解包为纯色。
    ///
    /// 如果填充不是纯色，此方法返回 `None`。
    pub fn color(&self) -> Option<Background> {
        match self {
            Fill::Color(color) => Some(*color),
        }
    }
}

impl Default for Fill {
    fn default() -> Self {
        Self::Color(Background::default())
    }
}

impl From<Hsla> for Fill {
    fn from(color: Hsla) -> Self {
        Self::Color(color.into())
    }
}

impl From<Rgba> for Fill {
    fn from(color: Rgba) -> Self {
        Self::Color(color.into())
    }
}

impl From<Background> for Fill {
    fn from(background: Background) -> Self {
        Self::Color(background)
    }
}

impl From<TextStyle> for HighlightStyle {
    fn from(other: TextStyle) -> Self {
        Self::from(&other)
    }
}

impl From<&TextStyle> for HighlightStyle {
    fn from(other: &TextStyle) -> Self {
        Self {
            color: Some(other.color),
            font_weight: Some(other.font_weight),
            font_style: Some(other.font_style),
            background_color: other.background_color,
            underline: other.underline,
            strikethrough: other.strikethrough,
            fade_out: None,
        }
    }
}

impl HighlightStyle {
    /// 创建仅包含颜色的高亮样式。
    pub fn color(color: Hsla) -> Self {
        Self {
            color: Some(color),
            ..Default::default()
        }
    }
    /// 将此高亮样式与另一个高亮样式混合。不连续的属性（如 font_weight 和 font_style）会被覆盖。
    #[must_use]
    pub fn highlight(self, other: HighlightStyle) -> Self {
        Self {
            color: other
                .color
                .map(|other_color| {
                    if let Some(color) = self.color {
                        color.blend(other_color)
                    } else {
                        other_color
                    }
                })
                .or(self.color),
            font_weight: other.font_weight.or(self.font_weight),
            font_style: other.font_style.or(self.font_style),
            background_color: other.background_color.or(self.background_color),
            underline: other.underline.or(self.underline),
            strikethrough: other.strikethrough.or(self.strikethrough),
            fade_out: other
                .fade_out
                .map(|source_fade| {
                    self.fade_out
                        .map(|dest_fade| (dest_fade * (1. + source_fade)).clamp(0., 1.))
                        .unwrap_or(source_fade)
                })
                .or(self.fade_out),
        }
    }
}

impl From<Hsla> for HighlightStyle {
    fn from(color: Hsla) -> Self {
        Self {
            color: Some(color),
            ..Default::default()
        }
    }
}

impl From<FontWeight> for HighlightStyle {
    fn from(font_weight: FontWeight) -> Self {
        Self {
            font_weight: Some(font_weight),
            ..Default::default()
        }
    }
}

impl From<FontStyle> for HighlightStyle {
    fn from(font_style: FontStyle) -> Self {
        Self {
            font_style: Some(font_style),
            ..Default::default()
        }
    }
}

impl From<Rgba> for HighlightStyle {
    fn from(color: Rgba) -> Self {
        Self {
            color: Some(color.into()),
            ..Default::default()
        }
    }
}

/// 合并两个迭代器中的高亮样式及其范围。
pub fn combine_highlights(
    a: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    b: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
    let mut endpoints = Vec::new();
    let mut highlights = Vec::new();
    for (range, highlight) in a.into_iter().chain(b) {
        if !range.is_empty() {
            let highlight_id = highlights.len();
            endpoints.push((range.start, highlight_id, true));
            endpoints.push((range.end, highlight_id, false));
            highlights.push(highlight);
        }
    }
    endpoints.sort_unstable_by_key(|(position, _, _)| *position);
    let mut endpoints = endpoints.into_iter().peekable();

    let mut active_styles = FxHashSet::default();
    let mut ix = 0;
    iter::from_fn(move || {
        while let Some((endpoint_ix, highlight_id, is_start)) = endpoints.peek() {
            let prev_index = mem::replace(&mut ix, *endpoint_ix);
            if ix > prev_index && !active_styles.is_empty() {
                let current_style = active_styles
                    .iter()
                    .fold(HighlightStyle::default(), |acc, highlight_id| {
                        acc.highlight(highlights[*highlight_id])
                    });
                return Some((prev_index..ix, current_style));
            }

            if *is_start {
                active_styles.insert(*highlight_id);
            } else {
                active_styles.remove(highlight_id);
            }
            endpoints.next();
        }
        None
    })
}

/// 用于控制子节点的对齐方式。对于 Flexbox，它控制交叉轴上的对齐；对于 Grid，它控制块轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-items)
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum AlignItems {
    /// 各项向轴的起始端紧凑排列。
    Start,
    /// 各项向轴的末端紧凑排列。
    End,
    /// 各项向轴相对于 flex 而言的起点紧凑排列。
    ///
    /// 对于 `flex_direction` 为 `RowReverse` 或 `ColumnReverse` 的 flex 容器，这等同于 `End`。在其他所有情况下，这等同于 `Start`。
    FlexStart,
    /// 各项向轴相对于 flex 而言的终点紧凑排列。
    ///
    /// 对于 `flex_direction` 为 `RowReverse` 或 `ColumnReverse` 的 flex 容器，这等同于 `Start`。在其他所有情况下，这等同于 `End`。
    FlexEnd,
    /// 各项沿交叉轴的中心紧凑排列。
    Center,
    /// 各项按基线对齐。
    Baseline,
    /// 拉伸以填满容器。
    Stretch,
}
/// 用于控制子节点的对齐方式。不适用于 Flexbox，在 flex 容器上指定时会被忽略。对于 Grid，它控制行内轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-items)
pub type JustifyItems = AlignItems;
/// 用于控制指定节点的对齐方式。覆盖父节点的 `AlignItems` 属性。对于 Flexbox，它控制交叉轴上的对齐；对于 Grid，它控制块轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-self)
pub type AlignSelf = AlignItems;
/// 用于控制指定节点的对齐方式。覆盖父节点的 `JustifyItems` 属性。不适用于 Flexbox，在 flex 子项上指定时会被忽略。对于 Grid，它控制行内轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-self)
pub type JustifySelf = AlignItems;

/// 设置内容项之间及周围的空间分布。对于 Flexbox，它控制交叉轴上的对齐；对于 Grid，它控制块轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/align-content)
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum AlignContent {
    /// 各项向轴的起始端紧凑排列。
    Start,
    /// 各项向轴的末端紧凑排列。
    End,
    /// 各项向轴相对于 flex 而言的起点紧凑排列。
    ///
    /// 对于 `flex_direction` 为 `RowReverse` 或 `ColumnReverse` 的 flex 容器，这等同于 `End`。在其他所有情况下，这等同于 `Start`。
    FlexStart,
    /// 各项向轴相对于 flex 而言的终点紧凑排列。
    ///
    /// 对于 `flex_direction` 为 `RowReverse` 或 `ColumnReverse` 的 flex 容器，这等同于 `Start`。在其他所有情况下，这等同于 `End`。
    FlexEnd,
    /// 各项围绕轴的中点居中。
    Center,
    /// 各项拉伸以填满容器。
    Stretch,
    /// 首项和末项与容器边缘齐平对齐（无间隙）。各项之间的间隙均匀分布。
    SpaceBetween,
    /// 首项和末项与容器边缘之间的间隙与各项之间的间隙完全**相同**。各间隙均匀分布。
    SpaceEvenly,
    /// 首项和末项与容器边缘之间的间隙恰好是各项之间间隙的**一半**。各间隙按这些比例均匀分布。
    SpaceAround,
}

/// 设置内容项之间及周围的空间分布。对于 Flexbox，它控制主轴上的对齐；对于 Grid，它控制行内轴上的对齐。
///
/// [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/justify-content)
pub type JustifyContent = AlignContent;

/// 设置此节点的子元素所使用的布局方式。
///
/// 默认值取决于启用了哪些 feature flag。优先级顺序为：Flex、Grid、Block、None。
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum Display {
    /// 子元素将遵循块布局算法。
    Block,
    /// 子元素将遵循弹性盒布局算法。
    #[default]
    Flex,
    /// 子元素将遵循 CSS Grid 布局算法。
    Grid,
    /// 子元素将不参与布局，并遵循绝对定位。
    None,
}

/// 控制 flex 项是强制放在一行中，还是可以换行到多行。
///
/// 默认为 [`FlexWrap::NoWrap`]。
///
/// [规范](https://www.w3.org/TR/css-flexbox-1/#flex-wrap-property)
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum FlexWrap {
    /// 各项不会换行，保持在单行中。
    #[default]
    NoWrap,
    /// 各项将根据此元素的 [`FlexDirection`] 换行。
    Wrap,
    /// 各项将沿与此元素的 [`FlexDirection`] 相反的方向换行。
    WrapReverse,
}

/// 弹性盒布局主轴的方向。
///
/// 始终有两条相互垂直的布局轴：主轴（或主方向）和交叉轴（或次方向）。添加项会使它们沿主轴相邻排列。在树的不同位置使用不同的值，可以创建复杂的轴对齐布局。
///
/// 各项始终相对于交叉轴对齐，并相对于主轴分布。
///
/// 默认行为是 [`FlexDirection::Row`]。
///
/// [规范](https://www.w3.org/TR/css-flexbox-1/#flex-direction-property)
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum FlexDirection {
    /// 将 +x 定义为主轴。
    ///
    /// 项将按从左到右的顺序添加到一行中。
    #[default]
    Row,
    /// 将 +y 定义为主轴。
    ///
    /// 项将按从上到下的顺序添加到一列中。
    Column,
    /// 将 -x 定义为主轴。
    ///
    /// 项将按从右到左的顺序添加到一行中。
    RowReverse,
    /// 将 -y 定义为主轴。
    ///
    /// 项将按从下到上的顺序添加到一列中。
    ColumnReverse,
}

/// 溢出其容器的子元素应如何影响布局。
///
/// 在 CSS 中，此属性的主要作用是控制父容器中溢出该容器的内容是否仍应显示、被裁剪，还是触发容器成为滚动容器。不过它也会对布局产生次要影响，主要包括：
///
///   - 对于 overflow 不为 `Visible` 的 Flexbox/CSS Grid 项，其自动最小大小为 `0`，而不是基于内容的大小。
///   - `Overflow::Scroll` 节点会在布局中预留滚动条空间（宽度由 `scrollbar_width` 属性控制）。
///
/// 在 Taffy 中，我们只实现与布局相关的次要影响，因为不涉及绘制。为滚动条预留的空间量由 `scrollbar_width` 属性控制。如果其为 `0`，那么 `Scroll` 的行为与 `Hidden` 完全相同。
///
/// <https://developer.mozilla.org/en-US/docs/Web/CSS/overflow>
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum Overflow {
    /// 此节点作为 flexbox/grid 项时，其自动最小大小应基于其内容的大小。溢出此节点的内容*应当*计入其父级的滚动区域。
    #[default]
    Visible,
    /// 此节点作为 flexbox/grid 项时，其自动最小大小应基于其内容的大小。溢出此节点的内容*不应*计入其父级的滚动区域。
    Clip,
    /// 此节点作为 flexbox/grid 项时，其自动最小大小应为 `0`。溢出此节点的内容*不应*计入其父级的滚动区域。
    Hidden,
    /// 此节点作为 flexbox/grid 项时，其自动最小大小应为 `0`。此外，应为滚动条预留空间。预留的空间量由 `scrollbar_width` 属性控制。溢出此节点的内容*不应*计入其父级的滚动区域。
    Scroll,
}

/// 此项的定位策略。
///
/// 这既控制如何为此项的 [`Style::position`] 字段确定原点，也控制此项是否受 flexbox 布局算法控制。
///
/// 警告：此枚举遵循 [CSS 的 `position` 属性](https://developer.mozilla.org/en-US/docs/Web/CSS/position) 的行为，可能不符合直觉。
///
/// [`Position::Relative`] 是默认值，这与 CSS 的默认行为不同。
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize, JsonSchema)]
// Copy of taffy::style type of the same name, to derive JsonSchema.
pub enum Position {
    /// 偏移量相对于布局算法给出的最终位置计算。偏移量不会影响任何其他项的位置；它们实际上是在最后应用的修正因子。
    #[default]
    Relative,
    /// 偏移量相对于此项最近的已定位祖先（如果有）计算。否则，它相对于原点放置。页面布局中不会为此项创建空间，其大小也不会改变。
    ///
    /// 警告：要完全退出布局，必须在 [`Style`] 对象上改用 [`Display::None`]。
    Absolute,
}

impl From<AlignItems> for taffy::style::AlignItems {
    fn from(value: AlignItems) -> Self {
        match value {
            AlignItems::Start => Self::START,
            AlignItems::End => Self::END,
            AlignItems::FlexStart => Self::FLEX_START,
            AlignItems::FlexEnd => Self::FLEX_END,
            AlignItems::Center => Self::CENTER,
            AlignItems::Baseline => Self::BASELINE,
            AlignItems::Stretch => Self::STRETCH,
        }
    }
}

impl From<AlignContent> for taffy::style::AlignContent {
    fn from(value: AlignContent) -> Self {
        match value {
            AlignContent::Start => Self::START,
            AlignContent::End => Self::END,
            AlignContent::FlexStart => Self::FLEX_START,
            AlignContent::FlexEnd => Self::FLEX_END,
            AlignContent::Center => Self::CENTER,
            AlignContent::Stretch => Self::STRETCH,
            AlignContent::SpaceBetween => Self::SPACE_BETWEEN,
            AlignContent::SpaceEvenly => Self::SPACE_EVENLY,
            AlignContent::SpaceAround => Self::SPACE_AROUND,
        }
    }
}

impl From<Display> for taffy::style::Display {
    fn from(value: Display) -> Self {
        match value {
            Display::Block => Self::Block,
            Display::Flex => Self::Flex,
            Display::Grid => Self::Grid,
            Display::None => Self::None,
        }
    }
}

impl From<FlexWrap> for taffy::style::FlexWrap {
    fn from(value: FlexWrap) -> Self {
        match value {
            FlexWrap::NoWrap => Self::NoWrap,
            FlexWrap::Wrap => Self::Wrap,
            FlexWrap::WrapReverse => Self::WrapReverse,
        }
    }
}

impl From<FlexDirection> for taffy::style::FlexDirection {
    fn from(value: FlexDirection) -> Self {
        match value {
            FlexDirection::Row => Self::Row,
            FlexDirection::Column => Self::Column,
            FlexDirection::RowReverse => Self::RowReverse,
            FlexDirection::ColumnReverse => Self::ColumnReverse,
        }
    }
}

impl From<Overflow> for taffy::style::Overflow {
    fn from(value: Overflow) -> Self {
        match value {
            Overflow::Visible => Self::Visible,
            Overflow::Clip => Self::Clip,
            Overflow::Hidden => Self::Hidden,
            Overflow::Scroll => Self::Scroll,
        }
    }
}

impl From<Position> for taffy::style::Position {
    fn from(value: Position) -> Self {
        match value {
            Position::Relative => Self::Relative,
            Position::Absolute => Self::Absolute,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{blue, green, px, red, yellow};

    use super::*;

    #[test]
    fn test_basic_highlight_style_combination() {
        let style_a = HighlightStyle::default();
        let style_b = HighlightStyle::default();
        let style_a = style_a.highlight(style_b);
        assert_eq!(
            style_a,
            HighlightStyle::default(),
            "Combining empty styles should not produce a non-empty style."
        );

        let style_b = HighlightStyle {
            color: Some(red()),
            strikethrough: Some(StrikethroughStyle {
                thickness: px(2.),
                color: Some(blue()),
            }),
            fade_out: Some(0.),
            font_style: Some(FontStyle::Italic),
            font_weight: Some(FontWeight(300.)),
            background_color: Some(yellow()),
            underline: Some(UnderlineStyle {
                thickness: px(2.),
                color: Some(red()),
                wavy: true,
            }),
        };
        let expected_style = style_b;

        let style_a = style_a.highlight(style_b);
        assert_eq!(
            style_a, expected_style,
            "Blending an empty style with another style should return the other style"
        );

        let style_b = style_b.highlight(Default::default());
        assert_eq!(
            style_b, expected_style,
            "Blending a style with an empty style should not change the style."
        );

        let style_c = expected_style;

        let style_d = HighlightStyle {
            color: Some(blue().alpha(0.7)),
            strikethrough: Some(StrikethroughStyle {
                thickness: px(4.),
                color: Some(crate::red()),
            }),
            fade_out: Some(0.),
            font_style: Some(FontStyle::Oblique),
            font_weight: Some(FontWeight(800.)),
            background_color: Some(green()),
            underline: Some(UnderlineStyle {
                thickness: px(4.),
                color: None,
                wavy: false,
            }),
        };

        let expected_style = HighlightStyle {
            color: Some(red().blend(blue().alpha(0.7))),
            strikethrough: Some(StrikethroughStyle {
                thickness: px(4.),
                color: Some(red()),
            }),
            // TODO this does not seem right
            fade_out: Some(0.),
            font_style: Some(FontStyle::Oblique),
            font_weight: Some(FontWeight(800.)),
            background_color: Some(green()),
            underline: Some(UnderlineStyle {
                thickness: px(4.),
                color: None,
                wavy: false,
            }),
        };

        let style_c = style_c.highlight(style_d);
        assert_eq!(
            style_c, expected_style,
            "Blending styles should blend properties where possible and override all others"
        );
    }

    #[test]
    fn test_combine_highlights() {
        assert_eq!(
            combine_highlights(
                [
                    (0..5, green().into()),
                    (4..10, FontWeight::BOLD.into()),
                    (15..20, yellow().into()),
                ],
                [
                    (2..6, FontStyle::Italic.into()),
                    (1..3, blue().into()),
                    (21..23, red().into()),
                ]
            )
            .collect::<Vec<_>>(),
            [
                (
                    0..1,
                    HighlightStyle {
                        color: Some(green()),
                        ..Default::default()
                    }
                ),
                (
                    1..2,
                    HighlightStyle {
                        color: Some(blue()),
                        ..Default::default()
                    }
                ),
                (
                    2..3,
                    HighlightStyle {
                        color: Some(blue()),
                        font_style: Some(FontStyle::Italic),
                        ..Default::default()
                    }
                ),
                (
                    3..4,
                    HighlightStyle {
                        color: Some(green()),
                        font_style: Some(FontStyle::Italic),
                        ..Default::default()
                    }
                ),
                (
                    4..5,
                    HighlightStyle {
                        color: Some(green()),
                        font_weight: Some(FontWeight::BOLD),
                        font_style: Some(FontStyle::Italic),
                        ..Default::default()
                    }
                ),
                (
                    5..6,
                    HighlightStyle {
                        font_weight: Some(FontWeight::BOLD),
                        font_style: Some(FontStyle::Italic),
                        ..Default::default()
                    }
                ),
                (
                    6..10,
                    HighlightStyle {
                        font_weight: Some(FontWeight::BOLD),
                        ..Default::default()
                    }
                ),
                (
                    15..20,
                    HighlightStyle {
                        color: Some(yellow()),
                        ..Default::default()
                    }
                ),
                (
                    21..23,
                    HighlightStyle {
                        color: Some(red()),
                        ..Default::default()
                    }
                )
            ]
        );
    }

    #[test]
    fn test_text_style_refinement() {
        let mut style = Style::default();
        style.refine(&StyleRefinement::default().text_size(px(20.0)));
        style.refine(&StyleRefinement::default().font_weight(FontWeight::SEMIBOLD));

        assert_eq!(
            Some(AbsoluteLength::from(px(20.0))),
            style.text_style().unwrap().font_size
        );

        assert_eq!(
            Some(FontWeight::SEMIBOLD),
            style.text_style().unwrap().font_weight
        );
    }
}
