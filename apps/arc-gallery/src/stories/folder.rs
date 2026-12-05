//! React Bits Folder：独立 3D 文件夹与固定预览框下方配置。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, Folder, FolderConfig, FolderDrop, FolderItem, FolderLayout, FolderMode,
    FolderOpenOn, FolderSelection, FolderTabPosition, FolderTheme, FolderVariant, Input,
    InputState, ScrubInput, Select, SelectOption, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "folder",
    stage: "P6",
    registry_id: "folder",
    name: Bilingual::new("交互文件夹 Folder", "Folder"),
    description: Bilingual::new(
        "可翻盖、翻书的立体文件夹。最多六张文档或照片，可展开、拖出、放回、放大查看；独立于漂浮文件夹菜单。",
        "A projected folder with flap and book covers, up to six documents or photos, drag-out/drop-back and click-to-zoom. Independent of FolderFloat.",
    ),
    preview_code: "Folder::new(\"projects\").label(\"Projects\").items([\"Brand guidelines\", \"Launch plan\", \"Moodboard\"])",
    when_to_use: &[Bilingual::new(
        "项目资料、相册或少量文档的趣味收纳入口。",
        "Playful collections of project documents and photos.",
    )],
    when_not_to_use: &[Bilingual::new(
        "大量文件管理或需要紧凑表格导航的场景。",
        "Large file managers or dense tabular navigation.",
    )],
    usage_intro: Bilingual::new(
        "open 为受控，default_open 为初始态；图片或自定义栅格内容通过 FolderItem::image(ImageSource) 接入。",
        "Use open for controlled state, default_open for initial state, and FolderItem::image(ImageSource) for images or rasterized custom content.",
    ),
    usage_code: "use arc_ui::{Folder, FolderConfig, FolderMode, FolderVariant};\nFolder::new(\"photos\").label(\"Photos\").config(FolderConfig {\n    mode: FolderMode::Book, variant: FolderVariant::Glass, ..Default::default()\n})",
    api_props: &[
        ApiPropDoc {
            name: "items / label",
            ty: "FolderItem[] / SharedString",
            default: "3 documents / empty",
            description: Bilingual::new(
                "最多六项，标题、描述、图片和替代文本；空列表回落到三张示例文档。",
                "Up to six entries with title, description, image and alt text; an empty list falls back to three documents.",
            ),
        },
        ApiPropDoc {
            name: "config.mode / variant / layout",
            ty: "FolderMode / FolderVariant / FolderLayout",
            default: "Flap / Solid / Spread",
            description: Bilingual::new(
                "Flap/Book；Solid/Glass/Matte；Spread/Stack/Row。",
                "Flap/Book; Solid/Glass/Matte; Spread/Stack/Row.",
            ),
        },
        ApiPropDoc {
            name: "config.color / paper_color / tab_position",
            ty: "Hsla / Hsla / FolderTabPosition",
            default: "#3d8bff / #ffffff / Right",
            description: Bilingual::new(
                "文件夹与纸色，标签位置 Left/Center/Right，宽度按真实字形测量。",
                "Folder/paper colors and Left/Center/Right tab, sized from actual glyph outlines.",
            ),
        },
        ApiPropDoc {
            name: "open / default_open / on_open_change",
            ty: "bool / bool / Fn(&bool, Window, App)",
            default: "None / false / None",
            description: Bilingual::new(
                "受控、非受控及开合通知；外部受控值不被内部覆盖。",
                "Controlled/uncontrolled state and open-change callback; controlled values are not mutated internally.",
            ),
        },
        ApiPropDoc {
            name: "config.open_on / close_on_outside_click",
            ty: "FolderOpenOn / bool",
            default: "Click / true",
            description: Bilingual::new(
                "点击或悬停开合；外部点击与 Escape 关闭。",
                "Click or hover opening; outside click and Escape closing.",
            ),
        },
        ApiPropDoc {
            name: "config.draggable / zoom_on_click / peek / intro",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "拖出与放回、点击聚焦、悬停探出、首次可见时落纸入场。",
                "Drag out/back, click-to-focus, hover peek and first-visible entrance.",
            ),
        },
        ApiPropDoc {
            name: "config.size / frost / tilt / speed / bounce",
            ty: "f32",
            default: "1 / 0.25 / 0.5 / 1 / 0.4",
            description: Bilingual::new(
                "整体尺寸、玻璃磨砂近似、指针倾斜、动画速度及弹性。",
                "Scale, approximate glass frost, pointer tilt, animation speed and bounce.",
            ),
        },
        ApiPropDoc {
            name: "config.theme",
            ty: "FolderTheme",
            default: "Dark",
            description: Bilingual::new("Dark/Light 调整阴影。", "Dark/Light shadow tuning."),
        },
        ApiPropDoc {
            name: "on_item_click / on_item_drop",
            ty: "Fn(&FolderSelection / &FolderDrop, Window, App)",
            default: "None",
            description: Bilingual::new(
                "返回完整 item 与 index；drop 额外返回 inside。",
                "Emits item and index; drop also emits inside.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "文件夹与展开纸张为可聚焦按钮；Enter/Space 激活，Escape 先退出放大，再关闭文件夹。",
        "Folder and exposed papers are focusable buttons; Enter/Space activate, Escape exits zoom before closing.",
    )],
    motion: &[Bilingual::new(
        "复用 arc-motion 物理弹簧；翻盖 -64°、翻书 -180°，纸张依上游顺序错开；减弱动画直接落到目标。",
        "Shared arc-motion springs, -64° flap and -180° book cover, staggered papers; reduced motion snaps to target.",
    )],
    responsive: &[Bilingual::new(
        "按 size 缩放，预留拖出工作区，溢出由 Gallery 固定预览框内部滚动。",
        "Size-scaled workspace; overflow scrolls inside the fixed Gallery preview.",
    )],
    performance: &[Bilingual::new(
        "静止后停止动画帧；字形后台缓存；照片采用 8×12 局部投影采样。",
        "Settled states stop requesting frames; background glyph cache; photos use 8×12 projected tiles.",
    )],
    ai_notes: &[Bilingual::new(
        "原生适配差异：glass 为半透明、磨砂色层和高光近似，无 WebGL 背景模糊/折射/色散；照片为分块投影，非逐像素透视。React children/content 以宿主渲染的 ImageSource 代替。",
        "Native differences: glass uses translucent frost/highlight approximations without WebGL backdrop blur/refraction/dispersion; photos use tiled rather than per-pixel perspective. React children/content map to host-rendered ImageSource.",
    )],
};

pub struct FolderStory {
    config: FolderConfig,
    label: Entity<InputState>,
    color: SharedString,
    paper: SharedString,
    count: usize,
    content: bool,
    photos: bool,
    images: Vec<FolderItem>,
    open: bool,
    revision: u64,
    message: SharedString,
}
impl FolderStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let label = cx.new(|cx| InputState::new(window, cx).default_value("Projects"));
        cx.observe(&label, |_, _, cx| cx.notify()).detach();
        Self {
            config: FolderConfig {
                size: 1.3,
                ..Default::default()
            },
            label,
            color: "#3d8bff".into(),
            paper: "#ffffff".into(),
            count: 3,
            content: false,
            photos: false,
            images: [
                (
                    include_bytes!("../../assets/accordion-gallery/canyon.jpg").as_slice(),
                    "Canyon",
                ),
                (
                    include_bytes!("../../assets/accordion-gallery/ridgeline.jpg").as_slice(),
                    "Ridgeline",
                ),
                (
                    include_bytes!("../../assets/accordion-gallery/falls.jpg").as_slice(),
                    "Falls",
                ),
                (
                    include_bytes!("../../assets/accordion-gallery/harbour.jpg").as_slice(),
                    "Harbour",
                ),
                (
                    include_bytes!("../../assets/accordion-gallery/skyline.jpg").as_slice(),
                    "Skyline",
                ),
            ]
            .into_iter()
            .map(|(bytes, title)| {
                FolderItem::new(title).alt(title).image(std::sync::Arc::new(
                    gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Jpeg, bytes.to_vec()),
                ))
            })
            .collect(),
            open: false,
            revision: 0,
            message: "点击文件夹打开；拖出纸张，或点击纸张放大查看".into(),
        }
    }
}
fn cell(e: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(e).into_any_element()
}
fn row(e: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(Spacing::S3)
        .children(e)
        .into_any_element()
}
impl Render for FolderStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        let mut config = self.config.clone();
        if let Some(c) = parse(&self.color) {
            config.color = c;
        }
        if let Some(c) = parse(&self.paper) {
            config.paper_color = c;
        }
        let names = [
            "Brand guidelines",
            "Launch plan",
            "Moodboard",
            "Research notes",
            "Design system",
            "Milestones",
        ];
        let items = (0..self.count)
            .map(|i| {
                if self.photos {
                    return self.images[i % self.images.len()].clone();
                }
                let item = FolderItem::new(names[i]);
                if self.content {
                    item.description("Project document")
                } else {
                    item
                }
            })
            .collect::<Vec<_>>();
        let preview = div().w_full().flex().items_center().justify_center().child(
            Folder::new(("folder-preview", self.revision))
                .label(self.label.read(cx).value())
                .items(items)
                .config(config)
                .open(self.open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .on_item_click(cx.listener(|this, event: &FolderSelection, _, cx| {
                    this.message = format!("{} · index {}", event.item.title, event.index).into();
                    cx.notify();
                }))
                .on_item_drop(cx.listener(|this, event: &FolderDrop, _, cx| {
                    this.message = format!(
                        "{} · {}",
                        event.item.title,
                        if event.inside {
                            "已放回文件夹"
                        } else {
                            "已留在工作区"
                        }
                    )
                    .into();
                    cx.notify();
                })),
        );
        macro_rules! select {($id:literal,$label:literal,$field:ident,$($key:literal=>$value:path),+)=>{cell(Select::new($id,$label).options([$ (SelectOption::new($key,$key)),+]).value(match self.config.$field{$($value=>$key),+}).on_value_change(cx.listener(|this,value:&SharedString,_,cx|{this.config.$field=match value.as_ref(){$($key=>$value,)+_=>return};cx.notify();})))}}
        macro_rules! num {
            ($f:ident,$label:literal,$lo:expr,$hi:expr,$step:expr) => {
                cell(
                    ScrubInput::new(concat!("folder-", stringify!($f)), $label)
                        .value(self.config.$f as f64)
                        .min($lo)
                        .max($hi)
                        .step($step)
                        .precision(2)
                        .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                            this.config.$f = *v as f32;
                            cx.notify();
                        })),
                )
            };
        }
        macro_rules! toggle {
            ($f:ident,$label:literal) => {
                cell(
                    Switch::new(concat!("folder-", stringify!($f)))
                        .label($label)
                        .checked(self.config.$f)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.config.$f = *v;
                            cx.notify();
                        })),
                )
            };
        }
        let panel=div().w_full().min_w_0().flex().flex_col().gap(Spacing::S3).p(Spacing::S4).rounded(Radii::CONTROL).border_1().border_color(colors.border).bg(colors.surface_raised)
            .child(div().text_size(Typography::TEXT_SM).font_semibold().child("Customize"))
            .child(row(vec![
                select!("folder-mode","Mode",mode,"Flap"=>FolderMode::Flap,"Book"=>FolderMode::Book),
                select!("folder-material","Material",variant,"Solid"=>FolderVariant::Solid,"Glass"=>FolderVariant::Glass,"Matte"=>FolderVariant::Matte),
                select!("folder-layout","Layout",layout,"Spread"=>FolderLayout::Spread,"Stack"=>FolderLayout::Stack,"Row"=>FolderLayout::Row),
            ]))
            .child(row(vec![cell(ColorPicker::new("folder-color").label("Color").value(self.color.clone()).on_value_change(cx.listener(|this,v:&SharedString,_,cx|{this.color=v.clone();cx.notify();}))),cell(ColorPicker::new("folder-paper").label("Paper").value(self.paper.clone()).on_value_change(cx.listener(|this,v:&SharedString,_,cx|{this.paper=v.clone();cx.notify();}))),cell(Input::new("folder-label","Label",&self.label))]))
            .child(row(vec![
                select!("folder-tab","Tab",tab_position,"Left"=>FolderTabPosition::Left,"Center"=>FolderTabPosition::Center,"Right"=>FolderTabPosition::Right),
                select!("folder-open-on","Open on",open_on,"Click"=>FolderOpenOn::Click,"Hover"=>FolderOpenOn::Hover),
                select!("folder-theme","Theme",theme,"Dark"=>FolderTheme::Dark,"Light"=>FolderTheme::Light),
            ]))
            .child(row(vec![num!(size,"Size",0.3,2.,0.1),num!(frost,"Frost",0.,1.,0.05),num!(tilt,"Tilt",0.,1.5,0.05)]))
            .child(row(vec![num!(speed,"Speed",0.2,3.,0.1),num!(bounce,"Bounce",0.,1.,0.05),cell(ScrubInput::new("folder-count","Items").value(self.count as f64).min(1.).max(6.).step(1.).precision(0).on_value_change(cx.listener(|this,v:&f64,_,cx|{this.count=(*v as usize).clamp(1,6);cx.notify();})))]))
            .child(row(vec![toggle!(peek,"Peek"),toggle!(intro,"Intro"),toggle!(draggable,"Draggable")]))
            .child(row(vec![toggle!(zoom_on_click,"Zoom on click"),toggle!(close_on_outside_click,"Close outside"),cell(Switch::new("folder-description").label("Descriptions").checked(self.content).on_checked_change(cx.listener(|this,v:&bool,_,cx|{this.content = *v;cx.notify();})))]))
            .child(Switch::new("folder-photos").label("照片 / Photos").checked(self.photos).on_checked_change(cx.listener(|this,v:&bool,_,cx|{this.photos = *v;cx.notify();})))
            .child(div().text_size(Typography::TEXT_XS).text_color(colors.text_muted).child(self.message.clone()))
            .child(Button::new("folder-replay").label("重播入场 / Replay intro").on_click(cx.listener(|this,_,_,cx|{this.revision+=1;this.open=false;cx.notify();})));
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
